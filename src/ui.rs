use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem, Paragraph, Wrap},
    Frame,
};
use std::time::{Duration, Instant};

use crate::cli::CliArgs;
use crate::models::{Component, GitHubStatusResponse, Incident};
use crate::notifications::NotificationManager;

#[derive(Debug, Clone, PartialEq)]
pub enum ViewMode {
    Incidents,
    Components,
}

pub struct App {
    pub status_data: Option<GitHubStatusResponse>,
    pub previous_status_data: Option<GitHubStatusResponse>,
    pub view_mode: ViewMode,
    pub selected_incident: usize,
    pub selected_component: usize,
    pub should_quit: bool,
    pub last_refresh: Option<Instant>,
    pub refresh_interval: Duration,
    pub pending_g: bool,
    pub notification_manager: NotificationManager,
    pub status_message: Option<(String, Instant)>,
}

impl App {
    pub fn new(cli_args: CliArgs) -> Self {
        let enabled = if cli_args.silent {
            false
        } else {
            cli_args.notify
        };

        let notification_manager = NotificationManager::new(cli_args.sound_file, enabled)
            .unwrap_or_else(|e| {
                eprintln!("Warning: Failed to initialize notification manager: {}", e);
                // Return a disabled notification manager
                NotificationManager::new(None, false).expect("Failed to create fallback notification manager")
            });

        Self {
            status_data: None,
            previous_status_data: None,
            view_mode: ViewMode::Incidents,
            selected_incident: 0,
            selected_component: 0,
            should_quit: false,
            last_refresh: None,
            refresh_interval: Duration::from_secs(60),
            pending_g: false,
            notification_manager,
            status_message: None,
        }
    }

    pub fn next_incident(&mut self) {
        if let Some(data) = &self.status_data {
            if !data.incidents.is_empty() {
                self.selected_incident = (self.selected_incident + 1) % data.incidents.len();
            }
        }
    }

    pub fn previous_incident(&mut self) {
        if let Some(data) = &self.status_data {
            if !data.incidents.is_empty() {
                if self.selected_incident > 0 {
                    self.selected_incident -= 1;
                } else {
                    self.selected_incident = data.incidents.len() - 1;
                }
            }
        }
    }

    pub fn jump_to_top(&mut self) {
        self.selected_incident = 0;
    }

    pub fn jump_to_bottom(&mut self) {
        if let Some(data) = &self.status_data {
            if !data.incidents.is_empty() {
                self.selected_incident = data.incidents.len() - 1;
            }
        }
    }

    pub fn half_page_down(&mut self) {
        if let Some(data) = &self.status_data {
            if !data.incidents.is_empty() {
                let half_page = 5;
                self.selected_incident =
                    (self.selected_incident + half_page).min(data.incidents.len() - 1);
            }
        }
    }

    pub fn half_page_up(&mut self) {
        let half_page = 5;
        self.selected_incident = self.selected_incident.saturating_sub(half_page);
    }

    pub fn toggle_view_mode(&mut self) {
        self.view_mode = match self.view_mode {
            ViewMode::Incidents => ViewMode::Components,
            ViewMode::Components => ViewMode::Incidents,
        };
    }

    pub fn next_component(&mut self) {
        let filtered_components = self.get_filtered_components();
        if !filtered_components.is_empty() {
            self.selected_component = (self.selected_component + 1) % filtered_components.len();
        }
    }

    pub fn previous_component(&mut self) {
        let filtered_components = self.get_filtered_components();
        if !filtered_components.is_empty() {
            if self.selected_component > 0 {
                self.selected_component -= 1;
            } else {
                self.selected_component = filtered_components.len() - 1;
            }
        }
    }

    pub fn jump_to_top_component(&mut self) {
        self.selected_component = 0;
    }

    pub fn jump_to_bottom_component(&mut self) {
        let filtered_components = self.get_filtered_components();
        if !filtered_components.is_empty() {
            self.selected_component = filtered_components.len() - 1;
        }
    }

    pub fn half_page_down_component(&mut self) {
        let filtered_components = self.get_filtered_components();
        if !filtered_components.is_empty() {
            let half_page = 5;
            self.selected_component =
                (self.selected_component + half_page).min(filtered_components.len() - 1);
        }
    }

    pub fn half_page_up_component(&mut self) {
        let half_page = 5;
        self.selected_component = self.selected_component.saturating_sub(half_page);
    }

    pub fn handle_status_changes(&mut self, changes: Vec<crate::change_detector::StatusChange>) {
        use crate::change_detector::ChangeType;

        for change in changes {
            match change.change_type {
                ChangeType::IncidentResolved(incident) => {
                    if self.notification_manager.should_notify_incident(&incident.id) {
                        if let Err(e) = self.notification_manager.play_notification() {
                            eprintln!("Failed to play notification: {}", e);
                        }
                        self.set_status_message(format!(
                            "Incident resolved: {}",
                            incident.name
                        ));
                    }
                }
                ChangeType::IncidentImproved {
                    incident,
                    old_status,
                    new_status,
                } => {
                    if self.notification_manager.should_notify_incident(&incident.id) {
                        if let Err(e) = self.notification_manager.play_notification() {
                            eprintln!("Failed to play notification: {}", e);
                        }
                        self.set_status_message(format!(
                            "Incident improved: {} ({} → {})",
                            incident.name, old_status, new_status
                        ));
                    }
                }
                ChangeType::ComponentRecovered {
                    component,
                    old_status,
                } => {
                    if self.notification_manager.should_notify_component(&component.id) {
                        if let Err(e) = self.notification_manager.play_notification() {
                            eprintln!("Failed to play notification: {}", e);
                        }
                        self.set_status_message(format!(
                            "Component recovered: {} ({} → operational)",
                            component.name, old_status
                        ));
                    }
                }
            }
        }
    }

    pub fn set_status_message(&mut self, message: String) {
        self.status_message = Some((message, Instant::now() + Duration::from_secs(3)));
    }

    pub fn toggle_incident_subscription(&mut self) {
        if let Some(data) = &self.status_data {
            if !data.incidents.is_empty() && self.selected_incident < data.incidents.len() {
                let incident = &data.incidents[self.selected_incident];
                if self.notification_manager.is_subscribed_incident(&incident.id) {
                    self.notification_manager.unsubscribe_incident(&incident.id);
                    self.set_status_message(format!("Unsubscribed from: {}", incident.name));
                } else {
                    self.notification_manager.subscribe_incident(incident.id.clone());
                    self.set_status_message(format!("Subscribed to: {}", incident.name));
                }
            }
        }
    }

    pub fn toggle_component_subscription(&mut self) {
        if let Some(data) = &self.status_data {
            let filtered_components = self.get_filtered_components();
            if !filtered_components.is_empty() && self.selected_component < filtered_components.len() {
                let component = &filtered_components[self.selected_component];
                if self.notification_manager.is_subscribed_component(&component.id) {
                    self.notification_manager.unsubscribe_component(&component.id);
                    self.set_status_message(format!("Unsubscribed from: {}", component.name));
                } else {
                    self.notification_manager.subscribe_component(component.id.clone());
                    self.set_status_message(format!("Subscribed to: {}", component.name));
                }
            }
        }
    }

    pub fn subscribe_all_broken_components(&mut self) {
        let filtered_components = self.get_filtered_components();
        let broken_components: Vec<_> = filtered_components
            .iter()
            .filter(|c| c.status != "operational")
            .collect();

        if broken_components.is_empty() {
            self.set_status_message("No broken components to subscribe to".to_string());
            return;
        }

        let count = broken_components.len();
        for component in broken_components {
            self.notification_manager.subscribe_component(component.id.clone());
        }

        self.set_status_message(format!("Subscribed to {} broken component{}", count, if count == 1 { "" } else { "s" }));
    }

    /// Filter out placeholder/informational components that aren't real services
    pub fn get_filtered_components(&self) -> Vec<Component> {
        if let Some(data) = &self.status_data {
            data.components
                .iter()
                .filter(|c| !c.name.starts_with("Visit www.githubstatus.com"))
                .cloned()
                .collect()
        } else {
            Vec::new()
        }
    }
}

pub fn render(f: &mut Frame, app: &App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(10),
            Constraint::Length(3),
        ])
        .split(f.area());

    render_header(f, chunks[0]);

    if app.status_data.is_some() {
        match app.view_mode {
            ViewMode::Incidents => render_content(f, chunks[1], app),
            ViewMode::Components => render_component_view(f, chunks[1], app),
        }
    } else {
        render_loading(f, chunks[1]);
    }

    render_footer(f, chunks[2], app);
}

fn render_header(f: &mut Frame, area: Rect) {
    let header = Paragraph::new("GitHub Status Monitor")
        .style(
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        )
        .block(Block::default().borders(Borders::ALL));
    f.render_widget(header, area);
}

fn render_content(f: &mut Frame, area: Rect, app: &App) {
    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(40), Constraint::Percentage(60)])
        .split(area);

    if let Some(data) = &app.status_data {
        render_incident_list(f, chunks[0], &data.incidents, app.selected_incident, app);

        if !data.incidents.is_empty() && app.selected_incident < data.incidents.len() {
            render_incident_details(f, chunks[1], &data.incidents[app.selected_incident]);
        }
    }
}

fn render_incident_list(f: &mut Frame, area: Rect, incidents: &[Incident], selected: usize, app: &App) {
    if incidents.is_empty() {
        let no_incidents = Paragraph::new("No unresolved incidents")
            .style(Style::default().fg(Color::Green))
            .block(Block::default().borders(Borders::ALL).title("Incidents"));
        f.render_widget(no_incidents, area);
        return;
    }

    let items: Vec<ListItem> = incidents
        .iter()
        .enumerate()
        .map(|(i, incident)| {
            let impact_color = match incident.impact.as_str() {
                "critical" => Color::Red,
                "major" => Color::Yellow,
                "minor" => Color::Blue,
                _ => Color::White,
            };

            let style = if i == selected {
                Style::default()
                    .fg(impact_color)
                    .add_modifier(Modifier::BOLD)
                    .bg(Color::DarkGray)
            } else {
                Style::default().fg(impact_color)
            };

            let sub_indicator = if app.notification_manager.is_subscribed_incident(&incident.id) {
                " [S]"
            } else {
                ""
            };

            let content = Line::from(vec![
                Span::styled(
                    format!("[{}] ", incident.impact.to_uppercase()),
                    Style::default()
                        .fg(impact_color)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::raw(&incident.name),
                Span::styled(sub_indicator, Style::default().fg(Color::Cyan)),
            ]);

            ListItem::new(content).style(style)
        })
        .collect();

    let list = List::new(items).block(Block::default().borders(Borders::ALL).title("Incidents"));

    f.render_widget(list, area);
}

#[allow(clippy::vec_init_then_push)]
fn render_incident_details(f: &mut Frame, area: Rect, incident: &Incident) {
    let mut text = Vec::new();

    text.push(Line::from(vec![
        Span::styled("Status: ", Style::default().add_modifier(Modifier::BOLD)),
        Span::raw(&incident.status),
    ]));

    text.push(Line::from(vec![
        Span::styled("Impact: ", Style::default().add_modifier(Modifier::BOLD)),
        Span::styled(
            &incident.impact,
            Style::default().fg(match incident.impact.as_str() {
                "critical" => Color::Red,
                "major" => Color::Yellow,
                "minor" => Color::Blue,
                _ => Color::White,
            }),
        ),
    ]));

    text.push(Line::from(vec![
        Span::styled("Started: ", Style::default().add_modifier(Modifier::BOLD)),
        Span::raw(
            incident
                .started_at
                .format("%Y-%m-%d %H:%M:%S UTC")
                .to_string(),
        ),
    ]));

    text.push(Line::from(""));
    text.push(Line::from(Span::styled(
        "Updates:",
        Style::default().add_modifier(Modifier::BOLD | Modifier::UNDERLINED),
    )));

    for update in &incident.incident_updates {
        text.push(Line::from(""));
        text.push(Line::from(vec![
            Span::styled(
                format!("[{}] ", update.status.to_uppercase()),
                Style::default().fg(Color::Cyan),
            ),
            Span::raw(update.created_at.format("%Y-%m-%d %H:%M UTC").to_string()),
        ]));
        text.push(Line::from(Span::raw(&update.body)));
    }

    let details = Paragraph::new(text)
        .block(Block::default().borders(Borders::ALL).title("Details"))
        .wrap(Wrap { trim: true });

    f.render_widget(details, area);
}

fn render_component_view(f: &mut Frame, area: Rect, app: &App) {
    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(40), Constraint::Percentage(60)])
        .split(area);

    let filtered_components = app.get_filtered_components();
    render_component_list(f, chunks[0], &filtered_components, app.selected_component, app);

    if !filtered_components.is_empty() && app.selected_component < filtered_components.len() {
        render_component_details(f, chunks[1], &filtered_components[app.selected_component]);
    }
}

fn render_component_list(f: &mut Frame, area: Rect, components: &[Component], selected: usize, app: &App) {
    if components.is_empty() {
        let no_components = Paragraph::new("No components available")
            .style(Style::default().fg(Color::Yellow))
            .block(Block::default().borders(Borders::ALL).title("Components"));
        f.render_widget(no_components, area);
        return;
    }

    let items: Vec<ListItem> = components
        .iter()
        .enumerate()
        .map(|(i, component)| {
            let status_color = match component.status.as_str() {
                "operational" => Color::Green,
                "degraded_performance" => Color::Yellow,
                "partial_outage" | "major_outage" => Color::Red,
                "under_maintenance" => Color::Blue,
                _ => Color::White,
            };

            let style = if i == selected {
                Style::default()
                    .fg(status_color)
                    .add_modifier(Modifier::BOLD)
                    .bg(Color::DarkGray)
            } else {
                Style::default().fg(status_color)
            };

            let status_indicator = match component.status.as_str() {
                "operational" => "✓",
                "degraded_performance" => "⚠",
                "partial_outage" | "major_outage" => "✗",
                "under_maintenance" => "⚙",
                _ => "?",
            };

            let sub_indicator = if app.notification_manager.is_subscribed_component(&component.id) {
                " [S]"
            } else {
                ""
            };

            let content = Line::from(vec![
                Span::styled(
                    format!("{} ", status_indicator),
                    Style::default()
                        .fg(status_color)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::raw(&component.name),
                Span::styled(sub_indicator, Style::default().fg(Color::Cyan)),
            ]);

            ListItem::new(content).style(style)
        })
        .collect();

    let list = List::new(items).block(Block::default().borders(Borders::ALL).title("Components"));

    f.render_widget(list, area);
}

fn render_component_details(f: &mut Frame, area: Rect, component: &Component) {
    let mut text = Vec::new();

    text.push(Line::from(vec![
        Span::styled("Name: ", Style::default().add_modifier(Modifier::BOLD)),
        Span::raw(&component.name),
    ]));

    let status_color = match component.status.as_str() {
        "operational" => Color::Green,
        "degraded_performance" => Color::Yellow,
        "partial_outage" | "major_outage" => Color::Red,
        "under_maintenance" => Color::Blue,
        _ => Color::White,
    };

    text.push(Line::from(vec![
        Span::styled("Status: ", Style::default().add_modifier(Modifier::BOLD)),
        Span::styled(&component.status, Style::default().fg(status_color)),
    ]));

    if let Some(description) = &component.description {
        text.push(Line::from(""));
        text.push(Line::from(vec![
            Span::styled(
                "Description: ",
                Style::default().add_modifier(Modifier::BOLD),
            ),
            Span::raw(description),
        ]));
    }

    text.push(Line::from(""));
    text.push(Line::from(vec![
        Span::styled("Created: ", Style::default().add_modifier(Modifier::BOLD)),
        Span::raw(
            component
                .created_at
                .format("%Y-%m-%d %H:%M:%S UTC")
                .to_string(),
        ),
    ]));

    text.push(Line::from(vec![
        Span::styled("Updated: ", Style::default().add_modifier(Modifier::BOLD)),
        Span::raw(
            component
                .updated_at
                .format("%Y-%m-%d %H:%M:%S UTC")
                .to_string(),
        ),
    ]));

    let details = Paragraph::new(text)
        .block(Block::default().borders(Borders::ALL).title("Component Details"))
        .wrap(Wrap { trim: true });

    f.render_widget(details, area);
}

fn render_loading(f: &mut Frame, area: Rect) {
    let loading = Paragraph::new("Loading GitHub status...")
        .style(Style::default().fg(Color::Yellow))
        .block(Block::default().borders(Borders::ALL));
    f.render_widget(loading, area);
}

fn render_footer(f: &mut Frame, area: Rect, app: &App) {
    let view_indicator = match app.view_mode {
        ViewMode::Incidents => "[Incidents]",
        ViewMode::Components => "[Components]",
    };

    let notify_status = if app.notification_manager.is_enabled() {
        "ON"
    } else {
        "OFF"
    };

    let subscribe_help = match app.view_mode {
        ViewMode::Incidents => "s: Subscribe",
        ViewMode::Components => "s: Subscribe | S: Sub all broken",
    };

    let mut footer_text = format!(
        "{} c: Toggle view | j/k: ↑↓ | gg/G: Jump | Ctrl-d/u: Page | r: Refresh | n: Notify [{}] | {} | q: Quit",
        view_indicator, notify_status, subscribe_help
    );

    if let Some(last_refresh) = app.last_refresh {
        let elapsed = last_refresh.elapsed();
        let remaining = app.refresh_interval.saturating_sub(elapsed);
        let remaining_secs = remaining.as_secs();

        footer_text.push_str(&format!(
            " | Last updated: {}s ago | Next refresh: {}s",
            elapsed.as_secs(),
            remaining_secs
        ));
    }

    // Display active status messages
    if let Some((msg, expiry)) = &app.status_message {
        if Instant::now() < *expiry {
            footer_text.push_str(&format!(" | {}", msg));
        }
    }

    let footer = Paragraph::new(footer_text)
        .style(Style::default().fg(Color::Gray))
        .block(Block::default().borders(Borders::ALL));
    f.render_widget(footer, area);
}
