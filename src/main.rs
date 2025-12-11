mod api;
mod change_detector;
mod cli;
mod models;
mod notifications;
mod ui;

use anyhow::Result;
use clap::Parser;
use crossterm::{
    event::{self, Event, KeyCode, KeyEventKind, KeyModifiers},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{backend::CrosstermBackend, Terminal};
use std::io;
use std::time::{Duration, Instant};

use ui::{App, ViewMode};

#[tokio::main]
async fn main() -> Result<()> {
    let cli_args = cli::CliArgs::parse();

    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let mut app = App::new(cli_args);
    let result = run_app(&mut terminal, &mut app).await;

    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen,)?;
    terminal.show_cursor()?;

    if let Err(err) = result {
        eprintln!("Error: {}", err);
    }

    Ok(())
}

async fn run_app<B: ratatui::backend::Backend>(
    terminal: &mut Terminal<B>,
    app: &mut App,
) -> Result<()> {
    app.status_data = Some(api::fetch_github_status().await?);
    app.last_refresh = Some(Instant::now());

    loop {
        terminal.draw(|f| ui::render(f, app))?;

        if event::poll(Duration::from_millis(100))? {
            if let Event::Key(key) = event::read()? {
                if key.kind == KeyEventKind::Press {
                    match (key.code, key.modifiers) {
                        (KeyCode::Char('q'), _) => {
                            app.should_quit = true;
                        }
                        (KeyCode::Char('c'), _) => {
                            app.toggle_view_mode();
                            app.pending_g = false;
                        }
                        (KeyCode::Char('r'), _) => {
                            // Save previous state before refresh
                            app.previous_status_data = app.status_data.clone();

                            // Fetch new data
                            app.status_data = Some(api::fetch_github_status().await?);
                            app.last_refresh = Some(Instant::now());

                            // Detect changes and handle notifications
                            if let (Some(old), Some(new)) = (&app.previous_status_data, &app.status_data) {
                                let changes = change_detector::detect_changes(old, new);
                                app.handle_status_changes(changes);
                            }

                            app.pending_g = false;
                        }
                        (KeyCode::Char('n'), _) => {
                            app.notification_manager.toggle();
                            let status = if app.notification_manager.is_enabled() {
                                "ON"
                            } else {
                                "OFF"
                            };
                            app.set_status_message(format!("Notifications: {}", status));
                            app.pending_g = false;
                        }
                        (KeyCode::Char('s'), _) => {
                            match app.view_mode {
                                ViewMode::Incidents => app.toggle_incident_subscription(),
                                ViewMode::Components => app.toggle_component_subscription(),
                            }
                            app.pending_g = false;
                        }
                        (KeyCode::Char('S'), _) => {
                            // Only works in components view
                            if app.view_mode == ViewMode::Components {
                                app.subscribe_all_broken_components();
                            }
                            app.pending_g = false;
                        }
                        (KeyCode::Down | KeyCode::Char('j'), _) => {
                            match app.view_mode {
                                ViewMode::Incidents => app.next_incident(),
                                ViewMode::Components => app.next_component(),
                            }
                            app.pending_g = false;
                        }
                        (KeyCode::Up | KeyCode::Char('k'), _) => {
                            match app.view_mode {
                                ViewMode::Incidents => app.previous_incident(),
                                ViewMode::Components => app.previous_component(),
                            }
                            app.pending_g = false;
                        }
                        (KeyCode::Char('g'), _) => {
                            if app.pending_g {
                                match app.view_mode {
                                    ViewMode::Incidents => app.jump_to_top(),
                                    ViewMode::Components => app.jump_to_top_component(),
                                }
                                app.pending_g = false;
                            } else {
                                app.pending_g = true;
                            }
                        }
                        (KeyCode::Char('G'), _) => {
                            match app.view_mode {
                                ViewMode::Incidents => app.jump_to_bottom(),
                                ViewMode::Components => app.jump_to_bottom_component(),
                            }
                            app.pending_g = false;
                        }
                        (KeyCode::Char('d'), KeyModifiers::CONTROL) => {
                            match app.view_mode {
                                ViewMode::Incidents => app.half_page_down(),
                                ViewMode::Components => app.half_page_down_component(),
                            }
                            app.pending_g = false;
                        }
                        (KeyCode::Char('u'), KeyModifiers::CONTROL) => {
                            match app.view_mode {
                                ViewMode::Incidents => app.half_page_up(),
                                ViewMode::Components => app.half_page_up_component(),
                            }
                            app.pending_g = false;
                        }
                        _ => {
                            app.pending_g = false;
                        }
                    }
                }
            }
        }

        if app.should_quit {
            return Ok(());
        }

        if let Some(last_refresh) = app.last_refresh {
            if last_refresh.elapsed() >= app.refresh_interval {
                // Save previous state before refresh
                app.previous_status_data = app.status_data.clone();

                // Fetch new data
                app.status_data = Some(api::fetch_github_status().await?);
                app.last_refresh = Some(Instant::now());

                // Detect changes and handle notifications
                if let (Some(old), Some(new)) = (&app.previous_status_data, &app.status_data) {
                    let changes = change_detector::detect_changes(old, new);
                    app.handle_status_changes(changes);
                }
            }
        }
    }
}
