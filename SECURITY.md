# Security Policy

## Privileges & Driver Notice
`zapret-control` embeds a Windows UAC manifest (`RequireAdministrator`) solely because `winws.exe` and the `WinDivert64.sys` kernel driver require Administrator privileges to filter and modify network packets.

- The application does **not** collect, store, or transmit any telemetry, credentials, or browsing history.
- On startup and every six hours while running, the app checks the public jdhka-dev/zapret-control release on GitHub. Manual checks reset this interval. Installing an app update requires user action. SHA-256 is checked when the release asset provides a SHA-256 digest.
- If the zapret directory is missing on startup, the app automatically downloads a Flowseal release. Enabling Watchdog also triggers periodic connectivity checks.
- User actions that make network requests include domain tests and the following checks and downloads:
  - **Fastest Path Scan** or **Quick Server Check** (HTTPS checks to Discord / YouTube / Cloudflare endpoints)
  - **Update IPSet** (downloads `ipset-service.txt` from `Flowseal/zapret-discord-youtube` on GitHub)
- Always download `zapret-discord-youtube` binaries only from the official [Flowseal releases](https://github.com/Flowseal/zapret-discord-youtube/releases).

## Reporting a Vulnerability
If you discover a security issue in `zapret-control`, please open a **Private Vulnerability Report** (Security Advisories) on GitHub rather than disclosing it publicly.
