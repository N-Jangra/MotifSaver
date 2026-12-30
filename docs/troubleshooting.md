# Troubleshooting

Start with `motifsaver status`, then the log:

```
journalctl -t motifsaverd --since today
```

| What happens | Why, and what to do |
|---|---|
| It never starts | Is the service running? `status` says. Turn it on under Settings. |
| `blocked by: …` | That application holds idle off, often a browser with a video. Close it or pause the video. |
| `held back: running on battery` | Plug in, or `motifsaver set run-on-battery on`. |
| The screen goes black instead | GNOME's Screen Blank comes first. Make it longer than the idle time. |
| A scene is skipped | It crashed twice. Restarting the service tries it again. |
| An XScreenSaver animation stays black | Some do under XWayland. Choose another. |
| It closes by itself | The log says why, such as `focus lost` or pointer movement. |
| Settings changed by mistake | **Settings → Backups → Restore**, if backups were switched on there beforehand. |
| Settings changes are ignored | `status` shows warnings about the settings file. |

To restart the service: switch **Screensaver** off and on again in the settings
window. After an update, log out and back in instead, so that the new service is
the one running.
