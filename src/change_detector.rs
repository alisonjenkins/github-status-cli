use crate::models::{Component, GitHubStatusResponse, Incident};

#[derive(Debug, Clone)]
pub struct StatusChange {
    pub change_type: ChangeType,
}

#[derive(Debug, Clone)]
pub enum ChangeType {
    IncidentResolved(Incident),
    IncidentImproved {
        incident: Incident,
        old_status: String,
        new_status: String,
    },
    ComponentRecovered {
        component: Component,
        old_status: String,
    },
}

pub fn detect_changes(
    old: &GitHubStatusResponse,
    new: &GitHubStatusResponse,
) -> Vec<StatusChange> {
    let mut changes = Vec::new();

    // Detect resolved incidents
    changes.extend(detect_resolved_incidents(old, new));

    // Detect incident status improvements
    changes.extend(detect_incident_improvements(old, new));

    // Detect component recoveries
    changes.extend(detect_component_recoveries(old, new));

    changes
}

fn detect_resolved_incidents(
    old: &GitHubStatusResponse,
    new: &GitHubStatusResponse,
) -> Vec<StatusChange> {
    let mut changes = Vec::new();

    for old_incident in &old.incidents {
        // Check if incident is no longer in new incidents or has been resolved
        let is_resolved = new
            .incidents
            .iter()
            .find(|i| i.id == old_incident.id)
            .map(|i| i.resolved_at.is_some())
            .unwrap_or(true); // If not found in new, it's resolved

        if is_resolved && old_incident.resolved_at.is_none() {
            changes.push(StatusChange {
                change_type: ChangeType::IncidentResolved(old_incident.clone()),
            });
        }
    }

    changes
}

fn detect_incident_improvements(
    old: &GitHubStatusResponse,
    new: &GitHubStatusResponse,
) -> Vec<StatusChange> {
    let mut changes = Vec::new();

    for new_incident in &new.incidents {
        if let Some(old_incident) = old.incidents.iter().find(|i| i.id == new_incident.id) {
            if is_status_improvement(&old_incident.status, &new_incident.status) {
                changes.push(StatusChange {
                    change_type: ChangeType::IncidentImproved {
                        incident: new_incident.clone(),
                        old_status: old_incident.status.clone(),
                        new_status: new_incident.status.clone(),
                    },
                });
            }
        }
    }

    changes
}

fn detect_component_recoveries(
    old: &GitHubStatusResponse,
    new: &GitHubStatusResponse,
) -> Vec<StatusChange> {
    let mut changes = Vec::new();

    for new_component in &new.components {
        if let Some(old_component) = old.components.iter().find(|c| c.id == new_component.id) {
            // Check if component recovered to operational
            if old_component.status != "operational" && new_component.status == "operational" {
                changes.push(StatusChange {
                    change_type: ChangeType::ComponentRecovered {
                        component: new_component.clone(),
                        old_status: old_component.status.clone(),
                    },
                });
            }
        }
    }

    changes
}

fn is_status_improvement(old_status: &str, new_status: &str) -> bool {
    let priority = |s: &str| match s {
        "resolved" => 4,
        "monitoring" => 3,
        "identified" => 2,
        "investigating" => 1,
        _ => 0,
    };

    priority(new_status) > priority(old_status)
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;

    #[test]
    fn test_status_improvement() {
        assert!(is_status_improvement("investigating", "identified"));
        assert!(is_status_improvement("investigating", "monitoring"));
        assert!(is_status_improvement("investigating", "resolved"));
        assert!(is_status_improvement("identified", "monitoring"));
        assert!(is_status_improvement("monitoring", "resolved"));

        assert!(!is_status_improvement("resolved", "monitoring"));
        assert!(!is_status_improvement("monitoring", "investigating"));
        assert!(!is_status_improvement("investigating", "investigating"));
    }
}
