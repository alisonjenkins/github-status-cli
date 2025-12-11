# Assets Directory

## Notification Sound

You can place a custom notification sound file in this directory to be used for audible notifications.

### Default Sound
The application will use a system beep if no custom sound file is provided.

### Custom Sound
To use a custom sound:
1. Place a WAV file in this directory (e.g., `notification.wav`)
2. Launch the application with the `--sound-file` flag:
   ```bash
   cargo run -- --sound-file assets/notification.wav
   ```

### Recommended Sound Properties
- Format: WAV
- Duration: 0.5-2 seconds
- Sample Rate: 44.1 kHz
- Bit Depth: 16-bit

### Free Sound Resources
- **Freesound.org**: https://freesound.org/ (CC0 and Creative Commons licensed sounds)
- **Zapsplat**: https://www.zapsplat.com/ (Free sound effects)
- **Notification Sounds**: https://notificationsounds.com/

Make sure to check the license of any sound file you use.
