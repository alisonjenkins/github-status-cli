use anyhow::{Context, Result};
use rodio::{Decoder, OutputStream, Sink};
use std::collections::HashSet;
use std::fs::File;
use std::io::BufReader;
use std::sync::Arc;
use std::time::{Duration, Instant};

// Embedded default notification sound (will be added later)
// const DEFAULT_SOUND: &[u8] = include_bytes!("../assets/notification.wav");

pub struct NotificationManager {
    enabled: bool,
    sound_file_path: Option<String>,
    subscribed_incidents: HashSet<String>,
    subscribed_components: HashSet<String>,
    last_notification: Option<Instant>,
    cooldown_duration: Duration,
    // Audio stream - kept alive for the lifetime of the manager
    _stream: Option<Arc<OutputStream>>,
    stream_handle: Option<Arc<rodio::OutputStreamHandle>>,
}

impl NotificationManager {
    pub fn new(sound_file: Option<String>, enabled: bool) -> Result<Self> {
        // Try to initialize audio output
        let (stream, handle) = match OutputStream::try_default() {
            Ok((s, h)) => (Some(Arc::new(s)), Some(Arc::new(h))),
            Err(e) => {
                eprintln!("Warning: Failed to initialize audio output: {}. Notifications will be disabled.", e);
                (None, None)
            }
        };

        Ok(Self {
            enabled: enabled && stream.is_some(),
            sound_file_path: sound_file,
            subscribed_incidents: HashSet::new(),
            subscribed_components: HashSet::new(),
            last_notification: None,
            cooldown_duration: Duration::from_secs(5),
            _stream: stream,
            stream_handle: handle,
        })
    }

    pub fn play_notification(&mut self) -> Result<()> {
        if !self.enabled {
            return Ok(());
        }

        // Check cooldown
        if let Some(last) = self.last_notification {
            if last.elapsed() < self.cooldown_duration {
                return Ok(()); // Skip notification due to cooldown
            }
        }

        if let Some(handle) = &self.stream_handle {
            let sink = Sink::try_new(handle)
                .context("Failed to create audio sink")?;

            // Try to load sound file
            if let Some(path) = &self.sound_file_path {
                match File::open(path) {
                    Ok(file) => {
                        let source = Decoder::new(BufReader::new(file))
                            .context("Failed to decode sound file")?;
                        sink.append(source);
                        sink.sleep_until_end();
                        self.last_notification = Some(Instant::now());
                        return Ok(());
                    }
                    Err(e) => {
                        eprintln!("Warning: Failed to open sound file '{}': {}. Falling back to system beep.", path, e);
                    }
                }
            }

            // Fallback: system beep
            print!("\x07");
            self.last_notification = Some(Instant::now());
        }

        Ok(())
    }

    pub fn toggle(&mut self) {
        self.enabled = !self.enabled && self.stream_handle.is_some();
    }

    pub fn is_enabled(&self) -> bool {
        self.enabled
    }

    pub fn subscribe_incident(&mut self, id: String) {
        self.subscribed_incidents.insert(id);
    }

    pub fn unsubscribe_incident(&mut self, id: &str) {
        self.subscribed_incidents.remove(id);
    }

    pub fn is_subscribed_incident(&self, id: &str) -> bool {
        self.subscribed_incidents.contains(id)
    }

    pub fn subscribe_component(&mut self, id: String) {
        self.subscribed_components.insert(id);
    }

    pub fn unsubscribe_component(&mut self, id: &str) {
        self.subscribed_components.remove(id);
    }

    pub fn is_subscribed_component(&self, id: &str) -> bool {
        self.subscribed_components.contains(id)
    }

    pub fn should_notify_incident(&self, id: &str) -> bool {
        self.enabled && self.subscribed_incidents.contains(id)
    }

    pub fn should_notify_component(&self, id: &str) -> bool {
        self.enabled && self.subscribed_components.contains(id)
    }

    pub fn get_subscribed_incidents(&self) -> &HashSet<String> {
        &self.subscribed_incidents
    }

    pub fn get_subscribed_components(&self) -> &HashSet<String> {
        &self.subscribed_components
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_subscription_management() {
        let mut manager = NotificationManager::new(None, false).unwrap();

        // Test incident subscription
        manager.subscribe_incident("inc-1".to_string());
        assert!(manager.is_subscribed_incident("inc-1"));
        assert!(!manager.is_subscribed_incident("inc-2"));

        manager.unsubscribe_incident("inc-1");
        assert!(!manager.is_subscribed_incident("inc-1"));

        // Test component subscription
        manager.subscribe_component("comp-1".to_string());
        assert!(manager.is_subscribed_component("comp-1"));
        assert!(!manager.is_subscribed_component("comp-2"));

        manager.unsubscribe_component("comp-1");
        assert!(!manager.is_subscribed_component("comp-1"));
    }

    #[test]
    fn test_toggle() {
        let mut manager = NotificationManager::new(None, false).unwrap();
        let initial_state = manager.is_enabled();

        manager.toggle();
        // Note: toggle might not change state if audio is unavailable
        if manager.stream_handle.is_some() {
            assert_ne!(manager.is_enabled(), initial_state);
        }
    }
}
