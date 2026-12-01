<div align="center">

<h1><picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/logo/kit/catlan-horizontal-dark.svg">
  <img src="docs/logo/kit/catlan-horizontal.svg" width="300" alt="catlan">
</picture></h1>

**The IT team's best friend, a cat.** Inventory, wiki, network diagrams, racks, monitoring, device health and tickets in a single web app, self-hosted and 100 % local.

![Version](https://img.shields.io/badge/version-2.3.0-blue)
![Rust](https://img.shields.io/badge/made%20in-Rust-b7410e)
![Binary](https://img.shields.io/badge/server-single%20binary-success)
![Data](https://img.shields.io/badge/data-only%20on%20your%20server-1f9d6a)
![License](https://img.shields.io/badge/license-GPL--3.0-blue)
[![Testers wanted](https://img.shields.io/badge/wanted-testers%20with%20real%20hardware-ff69b4)](#test-it-on-your-hardware)

[Español](README.md) · **English**

<img src="docs/screenshots/dashboard.png" alt="catlan dashboard" width="100%">

</div>

> [!NOTE]
> **The web interface is in Spanish.** This README is translated; menu and button names are kept in Spanish (with the
> English meaning next to them) so you can find them on screen.

> [!IMPORTANT]
> **catlan is now written in Rust.** Version 1.0 in Python (`catlan.py`) has been fully rewritten: the server is a
> **single binary** (`catlan` / `catlan.exe`) with the web app inside, and Kitty is now a **program** with a cat in the
> system tray so every user can reach IT. The web app, API, database, passwords and encrypted backups are **the same**:
> a Python install upgrades without losing anything ([how](#coming-from-the-python-version)).

> [!WARNING]
> **Before upgrading, back up `data/`** ([how to upgrade](#upgrading-catlan)). Moving to 2.0 means reinstalling Kitty
> on the PCs: see the [CHANGELOG](CHANGELOG.md).

> [!TIP]
> **Got a switch, a NAS, a UPS or an AD at hand?** catlan has been tested almost entirely with simulators and needs
> people to try it on real hardware. [Tell us how it goes](#test-it-on-your-hardware): anyone who finds a bug goes on
> the [hall of fame](HALL_OF_FAME.md). 🏆

## What's new

- **Domain users**: log in with Active Directory (LDAP) and with Entra ID, Google Workspace or Keycloak (OIDC); their
  domain groups decide who is admin, who edits and who only views. See [Domain users](#domain-users-ldap-and-oidc).
- **2.0: always HTTPS and Kitty pinned to catlan.** catlan creates its own certificate if you don't give it one, and
  the Kitty install command carries its fingerprint: nobody on the network can slip in another installer or watch the
  remote control screen. **Kitty must be reinstalled** (same command) for remote control and updates.
- **Data retention**, now under Administración → Sistema (Administration → System); and tested with 3,000 PCs running Kitty.

Every change, version by version, in [CHANGELOG.md](CHANGELOG.md). Security and how to report a bug:
[SECURITY.md](SECURITY.md).

<p align="center">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/logo/kit/catlan-horizontal-dark.svg">
  <img src="docs/logo/kit/catlan-horizontal.svg" width="220" alt="catlan">
</picture>
  &nbsp;&nbsp;&nbsp;&nbsp;
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/logo/kitty/kit/kitty-horizontal-dark.svg">
  <img src="docs/logo/kitty/kit/kitty-horizontal.svg" width="190" alt="Kitty">
</picture>
</p>

## What is it?

catlan is the web app of a sysadmin team, with **everything linked by each device's ID**: its inventory record, where
it's mounted in the rack, which diagram it appears in, which wiki pages mention it, whether it answers ping, how its
disks are doing and which tickets it has open. With a history of every change.

- **A single binary.** The web app, SQLite and the Kitty installers are inside: nothing to install on the server, no
  Python, no Node, no separate database. Copy it to a folder and run it.
- **Reliable.** Rust: no type errors in production, memory safe, and a binary that doesn't depend on what's installed
  on the machine. Crypto (AES, HMAC, PBKDF2, TLS) uses audited RustCrypto and rustls crates.
- **Fully local.** One SQLite database in `data/`. No cloud, no external accounts, no analytics or telemetry; the web
  app loads nothing from the Internet.
- **Built for day-to-day IT work** (interface in Spanish): keyboard shortcuts, global search, light and dark theme, mobile.

## Features

| | |
|---|---|
| <img src="docs/screenshots/inventario.png" alt="Inventory"> | **Inventory** · devices with IP, serial number, location, status and warranty end. Add them by hand, in bulk or by **discovering the network** (ping, SNMP and DNS). Live filter, **CSV export**, and expiring warranties on top with an alert. |
| <img src="docs/screenshots/equipo.png" alt="Device page"> | **Device page** · copy IP, instant ping, open its web UI, its monitor status and everything that mentions it: pages, diagrams, racks and tickets. |
| <img src="docs/screenshots/topologia.png" alt="Automatic topology"> | **Diagrams and automatic topology** · network diagrams with icons and, in one click, catlan reads a switch's **LLDP, CDP and MAC table** and draws which device is on which port. **Live**: links turn red if the port or device goes down and get thicker with more traffic. |
| <img src="docs/screenshots/rack.png" alt="Rack"> | **Racks** · cabinets laid out U by U, with annotatable switch ports, patch panels and PDUs. |
| | **Networks (IPAM)** · subnets with their free and used IPs, scanning and **conflicts**: an IP repeated in the inventory or a device answering without being in it. Automatic sweep every hour: **alert on new devices** on the network, once per IP. |
| | **Expirations** · licences, domains, certificates and contracts with an alert 30 days before and on the day, like warranties. |
| | **Syslog** · catlan listens on UDP 514 and what each inventory device sends shows up on its page (30 days). |
| | **Traffic** · who uses the bandwidth, per IP and per application, with **NetFlow v5/v9, IPFIX and sFlow v5** from your routers and switches (`CATLAN_FLOW_PORT`, off by default; 7 days). |
| <img src="docs/screenshots/monitor.png" alt="Monitor"> | **Monitor** · ping, TCP ports, websites, SSL certificates and DNS every few seconds. Alerts on screen, with a **sound per device**, and by email, Telegram or webhook. If a switch goes down, it alerts about the switch and not everything behind it. Monthly uptime report. |
| | **UPS** · battery, runtime, output load and whether it's on battery, over **SNMP** (UPS-MIB, RFC 1628), with alerts on power loss, low battery and power restored. |
| <img src="docs/screenshots/salud-kittens.png" alt="Hardware"> | **Hardware** and **PCs (Kitty)** · temperatures, disks, fans, RAID and ports over **SNMP v2c and v3** (Synology, QNAP, Cisco, HP/Aruba, Ubiquiti, MikroTik…), **printer toner and paper**, Hikvision recorders and **PCs with Kitty**, with charts up to 90 days. |
| | **Config backup** · the `running-config` of switches and routers (Cisco, HP/Aruba, MikroTik) over **SSH**, once a day, with the diff between versions and an alert when it changes. |
| <img src="docs/screenshots/incidencias.png" alt="Tickets"> | **Tickets** · priority, status, assigned person or group, follow-ups and child tickets, as a list or a **board**, with your **personal tasks and notes** alongside. Users open them **from Kitty**, on their PC; critical ones alert through your channels. |
| | **Status page** · `/estado`, no login, for your users: green, amber or red for the services an admin picks, with their public name, and the open tickets you publish. Off by default; never shows hosts or IPs. |
| <img src="docs/screenshots/salud-kitty.png" alt="A PC with Kitty"> | **Remote control** · see and drive the screen of a PC with Kitty from the browser, always with the permission of whoever is using it. No ports opened on the PC, and every session is logged. |
| <img src="docs/screenshots/wiki-guia.png" alt="Wiki"> | **Wiki** · Markdown procedures with a visual editor. `[[#id]]` links a device, `[[INC-n]]` a ticket and `[[Page]]` another page. A fresh install ships with the **catlan guide**. |
| <img src="docs/screenshots/buscador.png" alt="Search"> | **Global search** (`Alt+C` or `/`) · searches everything; `W:` wiki, `U:` devices, `T:` tickets and `L:` **where a MAC or IP is** (switch, port and rack). |
| <img src="docs/screenshots/opciones.png" alt="Administration"> | **Administration** (admins) · users and groups with edit or view-only permissions, configurable **alerts** with a test button, downloadable **backup** and a danger zone. |

Plus: a customizable **dashboard** (drag, resize, line, bar or pie charts), **Activity** with a snapshot of every
version, a guided **tutorial** the first time, a warning when two people edit the same thing at once, **undo**
(`Ctrl+Z`) on delete, **bulk edits** in the inventory, **scheduled maintenance**, **two-factor authentication**, a
**System** page under Administration, and the web app adapts to mobile.

<p align="center">
  <img src="docs/screenshots/dashboard-claro.png" width="64%" alt="Light theme">
  &nbsp;
  <img src="docs/screenshots/movil.png" width="22%" alt="On mobile">
</p>

## Quick start

Build it with Rust 1.85 or newer ([rustup.rs](https://rustup.rs)):

```bash
git clone https://github.com/TRristan/catlan.git
cd catlan
cargo build --release              # the server: target/release/catlan (catlan.exe on Windows)
cargo build --release -p kitty     # Windows only: kitty.exe, the PC program
./target/release/catlan
```

The binary needs nothing else: copy it wherever you like (with `kitty.exe` next to it, if you use it). Data goes to
`data/`, next to it. Or with Docker:

```bash
docker compose up -d
```

Open **http://localhost:8080** and log in with **admin / admin**: catlan asks you to change the password first thing.

Forgot your password? An admin sets a new one under **Administración → Usuarios y grupos** (Users and groups). If you're
the only admin, on the server (no need to stop catlan):

```bash
catlan restablecer admin          # or: docker compose exec catlan catlan restablecer admin
```

It prints a temporary password (to be changed on login), removes that user's two-factor authentication and closes
their sessions. Without a user, it lists the existing ones.

## Coming from the Python version

Everything is the same inside: same database (with its numbered migrations), same users and passwords, same encrypted
backups, same web app and same API. To switch:

1. Stop catlan (`Ctrl+C` or `docker compose down`) and back up the `data/` folder.
2. Build (or download) `catlan` and put it **in the folder where `catlan.py` was**, next to `data/`; or point to the
   folder with `CATLAN_DATA`. You no longer need `catlan.py`, `index.html` or Python.
3. Run it. When it sees the database, it applies whatever is missing and saves a copy in `data/` first.

The commands change name, not usage: `python catlan.py restablecer` → `catlan restablecer`, and
`python catlan.py descifrar` → `catlan descifrar`. The Kittys you already had installed **keep reporting** through
their PowerShell scheduled task; paste the install line on each PC again to move to the new program with its window:
the device record is kept.

## Mini tutorial: the first 10 minutes

<img src="docs/screenshots/tutorial.png" alt="Guided tutorial" width="100%">

1. **On first login**, a tutorial shows you where everything is (replay it under **Mi cuenta → Ayuda**, My account →
   Help). The Wiki has the **catlan guide** with all the details.
2. **Your team**: under **Administración → Usuarios y grupos** paste a list of names (or an Excel column) and hand
   out permissions with *edit* or *view-only* groups.
3. **Alerts**: under **Administración → General** set your email, a Telegram bot or a Slack, Teams or Discord webhook,
   and press «Enviar aviso de prueba» (send test alert).
4. **Inventory**: **Descubrir red** (Discover network) with your range (e.g. `10.0.0.0/24`) and add what it finds, or
   use **En serie** (bulk) to add many devices at once.
5. **Monitor**: «Vigilar» (Watch) what can't go down; choose how often and which sound plays when it does.
6. **Hardware**: «Añadir equipo» (Add device) with the IP and SNMP community of your NAS or switch. From there,
   **Dibujar topología** (Draw topology).
7. **PCs**: under **Inventario → Añadir con Kitty** (Add with Kitty) copy a line, paste it into PowerShell as
   administrator on the PC and accept it when it asks to join. It will show up under **PCs (Kitty)**.

## Kitty: catlan's cat on every PC

<p align="center">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/logo/kitty/kit/kitty-horizontal-dark.svg">
  <img src="docs/logo/kitty/kit/kitty-horizontal.svg" width="240" alt="Kitty">
</picture>
</p>

The command from **Inventario → Añadir con Kitty** (Windows PowerShell as administrator) installs **Kitty**, a small
program (`kitty.exe`, about 3.5 MB, in `Program Files\Kitty`) served by catlan itself:

- **Every 15 seconds**, `kitty servicio` (a scheduled task that starts with the PC, as SYSTEM) sends **only** name, OS,
  model, CPU, memory, disks, IPs, uptime, serial number and, every 5 minutes, the **errors and criticals from the Event
  Viewer** (System and Application, with user paths masked), shown on its PCs (Kitty) page; a critical one, like an
  unexpected shutdown, triggers an alert. Also the **patch status** (last installed, pending every 6 hours and pending
  reboot: alerts if a PC goes 30 days without patches) and a **security traffic light** (antivirus and its signatures,
  firewall, BitLocker and the built-in Administrator account). No users, processes or files.
- **Installed software, only if you turn it on** under **PCs (Kitty) → Programas → Inventario de programas** (off by
  default): name, version and publisher of what appears in "Installed apps", sent when it changes. Shown on each PC's
  page and searchable with **Alt+C** ("who has AnyDesk?"). Turning it off deletes what was collected. Portable apps and
  Store apps don't show up; Kitty for Linux and the PowerShell one don't send it.
- **A cat in the tray** of every user: a window in catlan's design to **reach IT** («¿Qué está fallando?», what's
  wrong?), follow **their tickets** (received, in progress, solved) and see **how the PC is doing** live. Each report
  reaches catlan as a ticket linked to the device record; if urgent, it alerts by email, Telegram or webhook. The
  window checks every 3 s whether it reaches catlan and shows it at the top.
- **Remote control** when IT asks: the window asks «¿Permitir?» (Allow?) — with no answer in 60 s, it declines on its
  own. If the user accepts, Kitty sends the screen (JPEG, only when it changes, up to about 10 per second) and applies
  the technician's mouse and keyboard. A bar shows while it lasts and has a button to **cut it off**.
- **Updates itself**: every 5 minutes the service compares its `kitty.exe` with the one catlan serves and, if it
  differs, downloads it, checks its sha256 and replaces itself; each user's window reopens with the new one.
- **Installs and updates software** that IT picks under **PCs (Kitty) → Programas**, with winget (included in Windows
  10 and 11). Installs machine-wide and checks for updates every hour. Removing one from the list doesn't uninstall it.
- **IT announcements** under **PCs (Kitty) → Avisos**: "Email will be down from 2 to 3 pm" to all PCs or a few. The
  Kitty window opens on its own to show it.
- **Chat with IT** from «Mis avisos» (My tickets): the user sees the notes IT marks as visible on the ticket and
  replies. If IT answers, Kitty opens on its own. When reporting, they can **attach a screenshot**, and while typing
  Kitty suggests the **wiki pages marked for self-help** («Sugerir en Kitty» when editing them).
- **PowerShell scripts** under **PCs (Kitty) → Scripts** (admins only): run on one or more PCs, Kitty runs them as
  SYSTEM (HTTPS only, up to 10 minutes) and the output is kept on the device page and in Activity.
- **Files over remote control**: the technician sends a file to the user's Downloads or requests one by path (up to
  20 MB, with the user's permissions; the user sees a notice for each one).
- **Wake the PC** from its page (Wake-on-LAN, with the MAC Kitty reports): reaches catlan's network and the PC's /24
  if the router lets the broadcast through.
- **Starts on its own** at login (Windows `Run` key) and **only a catlan admin can close it** from «Salir de Kitty»
  (Quit Kitty). Without a connection to catlan, it can't be closed from the menu. The window's X only hides it.

An admin approves each PC in catlan; until then it sends no events and can't open tickets. The device key is readable
only by SYSTEM; the window uses another one, which can only open tickets for that PC (at most 10 per hour). Pasting the
line again updates Kitty without losing the record. To remove it, in PowerShell as administrator:

```powershell
Unregister-ScheduledTask Kitty -Confirm:$false; Stop-Process -Name kitty -Force; Remove-ItemProperty HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Run Kitty; Remove-Item -Recurse "$env:ProgramFiles\Kitty", "$env:ProgramData\Kitty", HKLM:\SOFTWARE\Kitty
```

catlan serves `kitty.exe` if it's **next to its binary** or in its data folder (in Docker, in `/data`).

On **Linux** (with curl), the `curl … /kitty.sh | sudo sh` command from the same window sets up a systemd timer (or
cron) that sends the same **every 5 minutes**, with the journal's errors and criticals (no window, no remote control).
To remove it: `sudo sh /usr/local/lib/kitty-agent.sh quitar`.

## Your data

- Everything lives in **`data/catlan.db`** (SQLite) on the machine running catlan.
- catlan **only connects** to the devices and networks you ask it to watch, read or discover, and to the alert
  channels you configure (your mail server, `api.telegram.org` if you set a bot, your webhook).
- User passwords with PBKDF2-SHA256 (600,000 iterations); 10 failed attempts lock the IP out for 15 minutes.
- **Two-factor authentication** (TOTP, any authenticator app) from your user menu. Users who have it can't log in via
  Basic auth; if they lose their phone, an admin removes it.
- SNMP and alert credentials never leave through the web app. They're included in the backup, which is why the backup
  downloaded from the web **is encrypted with a password** (PBKDF2 + SHAKE-256 + HMAC-SHA256).
- **Always HTTPS**: without `CATLAN_CERT`, catlan creates a self-signed certificate in `data/tls.pem` and prints its
  SHA-256 fingerprint at startup (and under **Administración → Sistema**). The Kitty install command carries that
  fingerprint: PowerShell, curl and Kitty only talk to that certificate, and the installer checks `kitty.exe`'s SHA-256
  before installing it. Plain HTTP only answers the machine itself, the proxies in `CATLAN_PROXIES` and telemetry from
  Kittys installed before 2.0; the web app redirects to https, and without encryption there's no login, remote control
  or Kitty updates. **Older Kittys keep sending status, but must be reinstalled** (same command) for remote control,
  updates and pinning.

## Domain users (LDAP and OIDC)

Under **Administración → General → Inicio de sesión con el dominio** (Domain login; admins only). You can set one, the
other or both.

- **Active Directory / LDAP.** Server (`ldaps://dc1.company.local`) and domain (`company.local`). catlan binds **as
  the user themselves** (`john@company.local`; `john`, `john@company.local` or `COMPANY\john` all work), asks the
  domain who they are ("Who am I?", RFC 4532) and looks up their entry by `sAMAccountName` to read their groups
  (`memberOf`). No service account needed. **LDAPS only**: with plain LDAP the password would travel over the network.
  If the domain controller's certificate isn't from a CA the system knows, paste its SHA-256 fingerprint.
- **OIDC** (Entra ID, Google Workspace, Keycloak…). The issuer (`https://login.microsoftonline.com/<tenant>/v2.0`,
  `https://accounts.google.com`, `https://keycloak.company.com/realms/company`), the client id and secret. Register as
  redirect URI the one catlan shows (`https://catlan.company.local/api/sso/callback`). Authorization code flow with
  PKCE (S256), browser-bound `state` and `nonce`. The login page shows a «Entrar con…» (Sign in with…) button. Groups
  come from the `groups` claim (or whichever you choose): in Entra, enable "groups claim" on the app; in Keycloak, the
  "Group Membership" mapper. **Google doesn't send groups**: its verified email domain counts as the group `@company.com`.
- **Groups with access**, one per line: `domain group | catlan group` or `domain group | admin`. The domain group can
  be given by name (`IT`) or full DN (`CN=IT,OU=Groups,DC=company,DC=local`, then only that one). Anyone in none of
  them can't log in. On each login, their domain groups set admin and their catlan groups (edit or view-only); password
  and two-factor are the domain's.
- **Local users always keep working**, `admin` included: they log in with their catlan password even if the domain
  doesn't answer, and a domain user with the same name never takes over the local one (they can't log in until an admin
  deletes the local one). Keep `admin` with a long password and two-factor as an emergency entrance.
- Same attempt limit as local users (per IP and per user). A domain outage doesn't count as a failed attempt.
- Domain user sessions last **12 hours** (local ones, 30 days): someone who leaves the company loses access that same
  day. Over Basic auth (scripts), the domain password is cached for 10 minutes.

## Upgrading catlan

catlan only connects to GitHub when an admin asks. Under **Administración → Sistema → Actualizaciones** (Updates):

- **Buscar actualizaciones** (Check for updates) looks at the latest version published in
  [Releases](https://github.com/TRristan/catlan/releases).
- **Actualizar ahora** (Update now) downloads it, checks its sha256 against the release's `SHA256SUMS`, replaces the
  binary and restarts catlan. Before touching the database, catlan saves a copy, as always.
- **Actualizar solo** (Auto-update) does it once a day.

Works with the 64-bit Linux and Windows binaries. On **Docker**, update the image. If catlan runs as a systemd service,
give it `Restart=on-failure`: when it updates, it exits so systemd starts the new version.

To publish a version: bump the version in `Cargo.toml`, commit and create the tag (`git tag v1.1.0 && git push
--tags`). GitHub Actions builds catlan for Linux and Windows plus Kitty, and publishes the release with its `SHA256SUMS`.

## Configuration

Everything is configured from the web app. Optionally, with environment variables:

| Variable | Default | What it does |
|---|---|---|
| `CATLAN_PORT` | `8080` | Port |
| `CATLAN_DATA` | `data/` next to the binary | Database folder |
| `CATLAN_PASSWORD` | (empty) | Initial `admin` password. Empty: `admin`, to be changed on login |
| `CATLAN_SYSLOG_PORT` | `514` | UDP port of the syslog receiver (`0`: no syslog; on Linux, 514 needs root or `CAP_NET_BIND_SERVICE`) |
| `CATLAN_FLOW_PORT` | `0` | UDP port of the NetFlow, IPFIX and sFlow collector (typically `2055` or `6343`; `0`: off). Only accepts traffic from the IP of a Hardware device |
| `CATLAN_CERT` · `CATLAN_KEY` | (empty) | Your own certificate and key (PEM). Empty: self-signed in `data/tls.pem` |
| `CATLAN_PROXIES` | `127.0.0.1,::1` | Trusted proxies: `X-Forwarded-For` and `X-Forwarded-Proto` are only believed from them |
| `CATLAN_SMTP_HOST` · `_PORT` · `_USER` · `_PASS` | (empty) · `587` | Alert email (465 = direct SSL). Settings under **Administración → General** take precedence |
| `CATLAN_MAIL_FROM` · `CATLAN_MAIL_TO` | (empty) | Sender and recipients (comma separated) |
| `CATLAN_TELEGRAM_TOKEN` · `CATLAN_TELEGRAM_CHAT` | (empty) | Telegram alerts |
| `CATLAN_WEBHOOK_URL` | (empty) | Slack, Teams, Discord, Mattermost or Google Chat |

## Backups

**Administración → Descargar copia de seguridad** (Download backup) downloads the whole database encrypted with the
password you choose (`.catlan`); or copy `data/catlan.db` with catlan stopped. To restore, with catlan stopped:

```bash
catlan descifrar catlan-20261120-1800.catlan data/catlan.db
```

catlan also makes **one copy a day** in `data/backups/` and keeps the last 7 (listed under **Administración →
Sistema**). To restore one, with catlan stopped, copy it over `data/catlan.db`.

At startup, catlan checks the database (`PRAGMA integrity_check`), applies missing migrations (numbered, saving a copy
first) and refuses to open a database from a newer version. It uses SQLite in WAL mode: it survives power cuts better,
reads don't wait for writes and, when stopped (`Ctrl+C` or `docker stop`), it finishes the current write and leaves
everything inside `catlan.db`. If the monitor stops beating, the web app warns about it on every view.

## The repository

```text
src/          the server (Rust)
  server.rs     HTTPS and HTTP on the same port (tokio + hyper), per-connection and per-IP limits
  web/          the API: one route table per area (inventory, wiki, monitor, tickets, users, Kitty,
                remote), with each route's permission checked by a middleware; sessions and WebSockets
  remote.rs     remote control: the relay between the technician's browser and the PC's Kitty
  update.rs     updating catlan from GitHub (Releases)
  db.rs         SQLite: schema and numbered migrations
  monitor.rs    checks, alerts, summaries, SLA, syslog and IPAM
  snmp.rs       SNMP v2c and v3 (hand-written BER, USM auth and privacy)
  health.rs     per-vendor profiles, interfaces, topology and Kitty
  flows.rs      NetFlow v5/v9, IPFIX and sFlow v5 collector (hand-written), aggregated per minute
  configs.rs    daily switch and router config backup over SSH, with versions and diff
  crypto.rs     passwords, encrypted backups and TOTP
  ui/           the web app (dependency-free HTML, CSS and JS): index.html, css/ and js/; build.rs bundles
                them into a single page inside the binary, in name order (10-…, 20-…)
kitty/        Kitty: the PC program (kitty.exe) and its installers (kitty.ps1, kitty.sh)
  src/app.rs    the tray icon and window (WebView2)
  src/remote.rs remote control: screen capture, mouse and keyboard
  src/net.rs    talking to catlan and sending the PC's status
  src/update.rs self-updating with catlan's kitty.exe
  src/apps.rs   installing and updating the software IT picks (winget)
tests/        API tests against the binary (Python, no dependencies) and browser tests of the web app
              (test_ui.py, with Playwright)
docs/         screenshots, and in docs/logo/ the catlan and Kitty logos with their guide
```

## Development and tests

```bash
cargo test                           # internals: BER, AES and USM keys (official vectors), TOTP, encrypted backups, SLA…
cargo build --release
python tests/test_catlan.py          # full API against the binary (fake SMTP, webhook and SNMP agents)
pip install snmpsim pysmi cryptography
python tests/test_snmpv3.py          # SNMPv3 against the snmpsim simulator, all 7 auth/privacy combinations
python tests/test_topologia.py       # auto-topology (LLDP, CDP, MAC, ARP) against snmpsim, over v2c and v3
python tests/carga.py 1000 90         # load: 1,000 Kittys reporting every 15 s for 90 s (separate: slow)
```

The Python tests exercise the binary from the outside, through its API, the same way the web app uses it. GitHub
Actions builds and runs everything on every change (the server on Linux, Kitty on Windows).

## Test it on your hardware

I don't have a closet full of Cisco, MikroTik, UPSes and printers, but you might. What helps most right now:

1. Run catlan (one binary or `docker compose up -d`; nothing leaves your network) and point it at whatever you have:
   **Hardware → Añadir equipo** (Add device) with the IP and SNMP community, **Dibujar topología** (Draw topology) on
   a switch, config backup over SSH, NetFlow or sFlow from your router, your AD over LDAPS, or Kitty on a PC.
2. Open a [real-hardware test report](https://github.com/TRristan/catlan/issues/new?template=prueba-hardware.yml):
   a short form with the model, firmware and what happened. **"It works" helps too**: that's how I know what's tested.
3. Find a bug and you go on the [hall of fame](HALL_OF_FAME.md) with your name, your device and what you found.

Most wanted, because it's only been tested with simulators: **Cisco, HP/Aruba, Ubiquiti and MikroTik** switches (SNMP,
LLDP/CDP and SSH), **UPSes** with a network card, network **printers**, **Hikvision** recorders, **NetFlow, IPFIX and
sFlow** exporters, and real **Active Directory** or **Entra ID**. Security bugs go privately: [SECURITY.md](SECURITY.md).

## Status and known limits

- The API isn't documented yet (no OpenAPI) and may change; changes that require action bump the major version.
- The Kitty window is **Windows only**; on Linux, Kitty sends the device status without a window.
- The Docker image doesn't include `kitty.exe`: copy it to `/data` to serve it.
- SNMP profiles for Cisco, HP/Aruba, Ubiquiti, MikroTik, UPS (UPS-MIB), printers and Hikvision are **not yet tested
  on real hardware**; auto-topology is tested with simulated agents (snmpsim), not a physical switch. SSH config backup
  is tested against a simulated SSH server, not a real Cisco, HP or MikroTik. NetFlow, IPFIX and sFlow are tested with
  hand-crafted packets, not a real exporter; v9/IPFIX sampling isn't read.
- Remote control sees and drives **only the main screen** of the PC.
- A user can kill `kitty.exe` from Task Manager. Status reporting doesn't stop (the SYSTEM service does it) and Kitty
  reopens at the next login.
- With reports every 15 s, metric history takes more space. By default it's deleted after 7 days and hourly averages
  are kept for 400; change the days under **Administración → Sistema → Cuánto se guarda** (Data retention).
- catlan's automatic updates need versions published on GitHub (Releases); until the first one, «Buscar
  actualizaciones» says there are none.
- Domain users: direct AD groups only (no nested), no plain LDAP or StartTLS (LDAPS only), and in Entra with more than
  200 groups the id_token doesn't include them. Tested with a fake AD and OIDC provider, not a real one.
- Software on PCs: the same set for every Windows PC with Kitty (not per group), and only software available in
  winget. Not tested on real PCs yet.

## Requirements and tested limits

With `python tests/carga.py <devices> <seconds>`: fake Kittys, already approved, sending their status over HTTPS every
15 s. On a 16-thread Windows 11 desktop, client and catlan on the same machine, 90 s per run:

| PCs with Kitty | Reports/s | Errors | Median · p99 latency | catlan CPU (100 % = one core) | Memory |
|---|---|---|---|---|---|
| 500 | 33 | 0 | 5 ms · 29 ms | 7 % (max 11 %) | 15 MB |
| 1,000 | 67 | 0 | 5 ms · 30 ms | 15 % (max 24 %) | 17 MB |
| 3,000 | 200 | 0 | 7 ms · 32 ms | 54 % (max 64 %) | 19 MB |

Doesn't include the monitor (pings, SNMP) or technicians using the web app at the same time, and isn't measured on
small machines (Raspberry Pi, 1 vCPU VM): repeat it on your hardware before going past a few hundred devices.

## License

[GPL-3.0](LICENSE): you can use, study, modify and share it; if you distribute a modified version, it must also be
GPL-3.0 and come with its source.
