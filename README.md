# <img src="assets/icons/icon.svg" alt="" width="40" height="40" align="center"> StreamXtras

<!-- web:skip -->
[English](#english) · [Deutsch](#deutsch)
<!-- /web:skip -->

## English

Lightweight, self-hosted extras for your stream in OBS – chat box, alerts and more – as a free alternative to hosted overlay services.
A small companion app runs in the system tray, serves the overlays and a settings page on your computer and connects them to Twitch. No account with a third-party service, no tracking, no external fonts or scripts.

> Feedback and bug reports are welcome as [issues](../../issues). Not affiliated with or endorsed by Twitch, 7TV, BetterTTV, FrankerFaceZ or Chatterino. Twitch is a trademark of Twitch Interactive, Inc.

<p>
  <img src="assets/settings-en.png" alt="StreamXtras settings page with the Alert box tab and a follow alert in the live preview" width="49%">
  <img src="assets/overlay-example.png" alt="Alert box overlay with a test sub alert and the follower goal overlay on a dark background" width="49%">
</p>

### Features
- **Chat box** – reads the chat anonymously (no login), shows emotes from Twitch, 7TV, BetterTTV and FrankerFaceZ, highlights announcements, removes messages deleted by moderators and filters bots and words
- **Alert box** – alerts for follows, subscriptions, gift subs, cheers and raids with image or video, text and sound; variants per amount, tier or Twitch user; ten images and ten sounds are included, your own files can be uploaded
- **Goals** – follower goal and sub goal as a progress bar, set on the settings page or taken from your Twitch dashboard
- **Recent events** – the latest followers, subs, gift subs, cheers or raids, e.g. for a BRB scene
- **Top emotes** – the most used emotes in the chat over a chosen time
- **Text-to-speech** – reads alerts and viewer messages aloud with the voices of the operating system
- **Companion app** – tray icon, local settings page with live preview, settings that apply without reloading the OBS source

### Installation
**Windows:** download `StreamXtras-<version>-windows-x64-setup.exe` from [Releases](../../releases) and run it. It installs for the current user without administrator rights (to `%LOCALAPPDATA%\Programs\StreamXtras`); "Install for all users" installs to `C:\Program Files\StreamXtras` and asks for administrator rights. Options: Start menu entry (on), desktop shortcut (off), start with Windows (off). Instead of the installer you can use the portable archive `…-windows-x64-portable.zip`.

**macOS:** download `…-macos-arm64.dmg` (Apple silicon), open it and drag StreamXtras into the Applications folder. StreamXtras only appears in the menu bar, not in the Dock.

**Linux:** on Debian, Ubuntu, Linux Mint and similar, install `streamxtras_<version>_amd64.deb` (e.g. `sudo apt install ./streamxtras_1.3.0_amd64.deb`); on Fedora, openSUSE and similar, install `streamxtras-<version>-1.x86_64.rpm` (e.g. `sudo dnf install ./streamxtras-1.3.0-1.x86_64.rpm`). Both add StreamXtras to the application menu and recommend `espeak-ng` for text-to-speech. They need glibc 2.35 or newer (e.g. Ubuntu 22.04, Debian 12, Fedora 36). For other distributions, extract `…-linux-x64.tar.gz` to a folder of your choice and keep the `web` folder next to the program.

The app is not signed, so the system may warn on the first start:
- **Windows:** SmartScreen → "More info" → "Run anyway"
- **macOS:** the app is not notarized by Apple. On the first start macOS refuses to open it; then choose System Settings → Privacy & Security → "Open Anyway" (on older versions: right-click the app → "Open"). This is needed only once.
- **Linux:** start `streamxtras` (lowercase, as usual for commands there). The tray icon needs a desktop with StatusNotifierItem support (KDE Plasma, or GNOME with the AppIndicator extension); text-to-speech needs `espeak-ng`

With the portable archives, add a shortcut to your autostart to start StreamXtras with your system (Windows: press Win+R, enter `shell:startup`). Each download has a `.sha256` file to verify it. Changes are listed in the [changelog](CHANGELOG.md).

#### Installer parameters
| Parameter | Effect |
|---|---|
| `/CURRENTUSER` | Install for the current user only (default) |
| `/ALLUSERS` | Install for all users (asks for administrator rights) |
| `/DIR="C:\Path"` | Installation folder |
| `/SILENT`, `/VERYSILENT` | Without wizard (with or without progress window) |
| `/SUPPRESSMSGBOXES` | No message boxes in silent mode |
| `/TASKS="desktopicon,autostart"` | Selected options; `desktopicon` adds a desktop shortcut, `autostart` starts StreamXtras with Windows for the installing user. Without the parameter, both are off |
| `/NOICONS` | No Start menu entry |
| `/LOG="C:\Path\setup.log"` | Write a log file |

Example: `StreamXtras-1.1.0-windows-x64-setup.exe /VERYSILENT /SUPPRESSMSGBOXES /TASKS="autostart"`

Settings and overlays are stored per user and are not set by the installer. Uninstalling removes the program, its shortcuts and the autostart entry but keeps the settings and your uploaded files in `%APPDATA%\StreamXtras` and the Twitch login in `%LOCALAPPDATA%\StreamXtras`.

### Usage
1. Start the companion app. On the first start the settings page opens in your browser; later you open it with a click on the tray icon.
2. Log in with Twitch on the settings page (needed for alerts, goals, recent events and all badges) and check your channel in the chat box tab.
3. Copy the URL of an overlay from its tab (e.g. `http://127.0.0.1:47820/chatbox/`) and add it to OBS as a browser source with **Local file** unchecked. Use the same width and height as on the settings page.

#### Twitch login
Twitch opens with a code already filled in, you confirm, done. The login only grants read access (bits, channel point redemptions, subscriptions, followers, chat notifications for subscription tiers and messages, creator goals), is renewed automatically and stays valid as long as the app runs at least once every 30 days. If the settings page asks you to log in again after an update, a new feature needs another permission.

Release builds contain the Client ID of this project. To use your own Twitch application (or when building yourself), register one at [dev.twitch.tv](https://dev.twitch.tv/console) with client type **Public** and redirect URL `http://localhost`, and add its Client ID to `config.json`:

```json
{ "twitchClientId": "your-client-id" }
```

#### Chat box
All settings are edited on the settings page with a live preview: channel, number of messages, hiding after a time, animation, position, font, size, colors, message background, spacing, emote size, badges, third-party badges, readable name colors, third-party emote providers, filters, shared chat (streamer icons, messages from partner channels) and the browser source size. Saved changes apply to open chat boxes immediately; only a new channel, other third-party badges or other emote providers reload them.

Filters hide messages from chosen bots (Nightbot, StreamElements, Streamlabs, Moobot, Fossabot, WizeBot, Sery_Bot, SoundAlerts, KofiStreamBot, StreamStickers), from the streamer, from further accounts you enter (e.g. your Streamer.bot account) and messages with blocked words. A `*` at the end of a word also matches longer words.

Third-party badges from 7TV, BetterTTV, FrankerFaceZ and Chatterino are off by default and can be turned on one by one.

URL parameters override the stored settings for a single browser source, e.g. `?channel=othername&fontSize=24`. The parameter names are the keys in the `chatbox` section of `config.json`. Users who never picked a name color get a fixed color from Twitch's palette, based on their user ID, instead of a random one.

#### Alert box
The alert box shows one alert at a time; further alerts wait in a queue. Alerts always belong to the logged-in channel. The list on the left switches between the general settings and the alert types; the checkbox next to a type turns it on or off. Every type has the same options: text with placeholders (`{name}`, `{amount}` for months, gifted subs, bits or viewers, `{tier}`, `{message}`), image or video, the profile picture of the user instead, sound, duration and text-to-speech. Videos play to the end with their own sound.

Variants replace these options for single alerts, e.g. for exactly 67 bits, from 500 bits on, for a subscription tier or for a raid by a certain streamer. The first matching variant wins. In the test row below the preview you can enter a number, a tier, a Twitch name and a message: "Show in preview" plays the alert in the preview, "Send to OBS" in every open alert box. To mix the sound in OBS, enable "Control audio via OBS" in the browser source.

The "Live" row controls all open alert boxes: replay the last real alert, skip the alert shown right now (e.g. during a raid) or pause alerts, e.g. while recording. While paused, new alerts wait in the queue and a banner on every tab of the settings page shows it. The pause ends when the companion app restarts.

To show only some alert types in a browser source, add them to the URL, e.g. `http://127.0.0.1:47820/alertbox/?types=follow,raid`. Available types: `follow`, `sub`, `gift`, `cheer`, `raid`.

Text-to-speech is off by default and is turned on per alert type, with a minimum for gift subs and cheers and a choice of tiers for subscriptions. Voice, volume and maximum length are set under General. Cheer emotes like `Cheer100` are removed before reading.

Uploaded files (MP3, OGG, WAV, PNG, GIF, WebP, JPEG, MP4, WebM, up to 50 MB) are stored in the `media` folder inside the configuration folder. The file type is detected from the content; SVG files are not accepted.

#### Goals, recent events and top emotes
- Goals: `http://127.0.0.1:47820/goal/?goal=followers` or `?goal=subs`. Each goal uses either the target set on the settings page or the active goal from your Twitch creator dashboard, which moderators can set as well and which updates live.
- Recent events: `http://127.0.0.1:47820/recent/?type=follow` (also `sub`, `gift`, `cheer`, `raid`). Test alerts are not listed.
- Top emotes: `http://127.0.0.1:47820/topemotes/` counts every emote once per message, starting when the browser source is loaded.

#### Languages
The settings page, the diagnostics page and the tray menu are available in several languages, see [LANGUAGES.md](LANGUAGES.md). By default StreamXtras follows the display language of your system; the selection at the top right of the settings page overrides it. Dialects and fun languages are only offered there. The tray menu switches after StreamXtras restarts. Texts that appear in the stream, such as the alert texts, are settings and stay as you entered them.

All translations were generated by Claude (AI); reviewed files name the reviewer. Corrections are welcome as an issue or pull request. To try your own translation, copy `web/lang/en.lang` to `lang/<code>.lang` in the settings folder (Windows: `%APPDATA%\StreamXtras\lang`) and translate the texts; missing texts fall back to English.

#### Updates
When the settings page is opened, the companion app checks at most once a day whether a newer release exists and then shows a link to it next to the version. Nothing is downloaded or installed automatically. "Check for updates" at the bottom of the settings page turns the check off (`"checkForUpdates": false` in `config.json`); then no request goes to GitHub.

### How it works
The companion app is a small Rust program with a tray icon and a web server that only listens on `127.0.0.1` (port 47820). It serves the overlays and the settings page from its `web` folder; OBS shows the overlays as browser sources. Settings are sent to open overlays as they change, so OBS never has to reload them.

The chat box and the top emotes connect to the Twitch chat themselves, anonymously and read-only. With the Twitch login, the companion app receives follows, subscriptions, gift subs, cheers, raids and goal changes through Twitch EventSub and passes them to the overlays. Text-to-speech uses the speech engine of the operating system (Windows voices, `say` on macOS, `espeak-ng` on Linux).

All data stays in the folders of your user account. On Windows, everything that belongs to you and may roam with your profile is in `%APPDATA%\StreamXtras`, everything bound to this computer in `%LOCALAPPDATA%\StreamXtras`. On macOS (`~/Library/Application Support/StreamXtras`) and Linux (`~/.config/streamxtras`) everything is in one folder.

| File | Content | Windows folder |
|---|---|---|
| `config.json` | Settings of all overlays, the language, the port and the update check | `%APPDATA%` |
| `history.json` | The latest 20 events per type for the recent events | `%APPDATA%` |
| `media/` | Your uploaded images, videos and sounds | `%APPDATA%` |
| `lang/` | Your own language files (optional) | `%APPDATA%` |
| `twitch-token.json` | Twitch login (access and refresh token) | `%LOCALAPPDATA%` |
| `update-check.json` | Time and result of the last update check | `%LOCALAPPDATA%` |

### Privacy
StreamXtras has no telemetry and no server of its own. Besides the companion app on your computer, the settings page and the overlays only contact the services in this table; the companion app itself only contacts Twitch and GitHub. These network accesses exist:

| Access | When | Sent | Received |
|---|---|---|---|
| Twitch chat (`irc-ws.chat.twitch.tv`) | Chat box, top emotes, diagnostics | The channel name, anonymously | Chat messages of the channel |
| 7TV, BetterTTV, FrankerFaceZ APIs | Chat box and top emotes (per provider switchable), diagnostics (global emotes) | The Twitch ID of the channel | Emote lists |
| Emote, badge and profile images (Twitch, 7TV, BetterTTV, FrankerFaceZ, Chatterino) | Whenever an image is shown | The image address, without referrer | The image |
| Third-party badge lists (BetterTTV, FrankerFaceZ, Chatterino, 7TV) | Only when turned on, off by default | 7TV: the Twitch ID of each chatter | Badge lists |
| Twitch login and API (`id.twitch.tv`, `api.twitch.tv`, `eventsub.wss.twitch.tv`) | Only when logged in | Your login token, your channel ID, the IDs of the users shown and Twitch names entered in the test row | Badges, profile pictures, cheermotes, follower and subscriber counts, goals and live events |
| GitHub releases (`api.github.com`) | At most once a day when the settings page is opened; can be turned off at the bottom of the settings page | A request without personal data | The latest version number and its link |

The Twitch token never leaves the companion app except to Twitch itself. Without the Twitch login, only the anonymous chat, the emote providers, the emote and badge images, the third-party badges if turned on and the update check unless turned off remain.

<!-- web:skip -->

### Building
Requires [Node.js](https://nodejs.org/) (LTS) for the overlays and [Rust](https://www.rust-lang.org/) (stable) for the companion app. The only Node dependencies are development tools: the TypeScript compiler and Biome.

```
npm install
npm run watch
```

`npm run watch` compiles `src/` to `web/scripts/` on every change. In a second terminal start the companion app, which serves `web/` from the repository in debug builds:

```
cd companion
cargo run
```

On Windows PowerShell with a restrictive execution policy, use `npm.cmd` instead of `npm`.

Tests: `npm test` for the overlays, `cargo test` in `companion/` for the companion app. `npm run check` checks formatting and lint of the TypeScript, CSS and HTML files with Biome, `npm run format` fixes them. The diagnostics page (`/diagnostics/`) checks the emote APIs and the anonymous Twitch chat connection. The included sounds are generated by `tools/generate-sounds.js`, the included images are plain SVG files in `web/assets/images`.

The icons in [`assets/icons`](assets/icons) (ICO and PNG in all common sizes) are generated from `icon.svg` with [`render-icons.mjs`](https://github.com/TripleT3005/TripleT3005/blob/main/scripts/render-icons.mjs), which needs Node.js and Edge or Chrome: `node render-icons.mjs assets/icons`. The companion, the setup, the Linux and macOS packages, the favicon of the web pages and the release announcement take their icon from there.

Releases: a new version in `companion/Cargo.toml`, `package.json` and `package-lock.json` (CI checks that all of them and the newest changelog section match) together with a section for it in [CHANGELOG.md](CHANGELOG.md) creates a release when merged into `main`; the changelog section becomes the release notes. The repository address is set once as `repository` in `companion/Cargo.toml`; the program, the installer and the Linux packages take it from there, and `cargo test --test version` checks that. Versions `0.x` and versions with a suffix such as `1.1.0-beta.1` are published as pre-releases. Every release file gets a `.sha256` file and a build provenance attestation, verifiable with `gh attestation verify FILE --repo TripleT3005/StreamXtras`. The Linux build runs on Ubuntu 22.04 and checks that the program needs at most glibc 2.35. Pull requests that change the release workflow, the installer or `build.rs` build and package everything as a dry run without publishing. The release workflow needs the repository secret `TWITCH_CLIENT_ID`; `VT_API_KEY` (VirusTotal) and `DISCORD_WEBHOOK` (release announcement on Discord) are optional. Reading the version, the changelog and license checks, the Linux packages, the installer and publishing use the shared actions from [TripleT3005/TripleT3005](https://github.com/TripleT3005/TripleT3005/tree/main/actions).

Dependabot updates of components built into the companion app are not entered in the changelog one by one, but collected in the section of the next version, in English and German, e.g. `Updated third-party components: ureq 3.5.1.` [`dependency_updates.py`](https://github.com/TripleT3005/TripleT3005/blob/main/scripts/dependency_updates.py) lists them since the last release and suggests the entry: `python dependency_updates.py --manifest-path companion/Cargo.toml` in the repository. The release workflow fails if one of them is missing from the section of the new version.

<!-- /web:skip -->

### License
[MIT](LICENSE)

Release packages, the installer and the Linux packages include `THIRD-PARTY-LICENSES.txt` with the licenses of all third-party components built into the companion app; the overlays contain no third-party code. The CI fails if a dependency uses a license that is not on the allow list in [`third_party_licenses.py`](https://github.com/TripleT3005/TripleT3005/blob/main/scripts/third_party_licenses.py). The list is created with Python 3 (standard library only), e.g. `python third_party_licenses.py --manifest-path companion/Cargo.toml --rust-std --output THIRD-PARTY-LICENSES.txt` in the repository; the Windows installer needs this file.

## Deutsch

Schlanke, selbst betriebene Extras für deinen Stream in OBS – Chatbox, Alerts und mehr – als kostenlose Alternative zu gehosteten Overlay-Diensten.
Eine kleine Companion-App läuft im Infobereich (Tray), liefert die Overlays und eine Einstellungsseite auf deinem Rechner aus und verbindet sie mit Twitch. Kein Konto bei einem Drittanbieter, kein Tracking, keine externen Schriften oder Skripte.

> Rückmeldungen und Fehlerberichte gern als [Issue](../../issues). Keine Verbindung zu Twitch, 7TV, BetterTTV, FrankerFaceZ oder Chatterino und nicht von ihnen unterstützt. Twitch ist eine Marke von Twitch Interactive, Inc.

<p>
  <img src="assets/settings-de.png" alt="StreamXtras-Einstellungsseite mit dem Tab Alertbox und einem Follow-Alert in der Live-Vorschau" width="49%">
  <img src="assets/overlay-example.png" alt="Alertbox-Overlay mit einem Test-Abo-Alert und dem Overlay für das Follower-Ziel auf dunklem Hintergrund" width="49%">
</p>

### Funktionen
- **Chatbox** – liest den Chat anonym (ohne Login), zeigt Emotes von Twitch, 7TV, BetterTTV und FrankerFaceZ, hebt Ankündigungen hervor, entfernt von Moderatoren gelöschte Nachrichten und filtert Bots und Wörter
- **Alertbox** – Alerts für Follows, Abos, Geschenkabos, Cheers und Raids mit Bild oder Video, Text und Sound; Varianten je Anzahl, Stufe oder Twitch-Nutzer; zehn Bilder und zehn Sounds sind dabei, eigene Dateien lassen sich hochladen
- **Ziele** – Follower- und Sub-Goal als Fortschrittsbalken, auf der Einstellungsseite festgelegt oder aus deinem Twitch-Dashboard übernommen
- **Letzte Ereignisse** – die letzten Follower, Abos, Geschenkabos, Cheers oder Raids, z. B. für eine BRB-Szene
- **Top-Emotes** – die meistgenutzten Emotes im Chat über einen gewählten Zeitraum
- **Sprachausgabe** – liest Alerts und Zuschauer-Nachrichten mit den Stimmen des Betriebssystems vor
- **Companion-App** – Tray-Icon, lokale Einstellungsseite mit Live-Vorschau, Einstellungen wirken ohne Neuladen der OBS-Quelle

### Installation
**Windows:** `StreamXtras-<Version>-windows-x64-setup.exe` unter [Releases](../../releases) herunterladen und ausführen. Es installiert für den aktuellen Benutzer ohne Administratorrechte (nach `%LOCALAPPDATA%\Programs\StreamXtras`); „Für alle Benutzer installieren“ installiert nach `C:\Program Files\StreamXtras` und fragt nach Administratorrechten. Optionen: Startmenü-Eintrag (an), Desktop-Verknüpfung (aus), mit Windows starten (aus). Statt des Installers geht auch das portable Archiv `…-windows-x64-portable.zip`.

**macOS:** `…-macos-arm64.dmg` (Apple Silicon) herunterladen, öffnen und StreamXtras in den Ordner Programme ziehen. StreamXtras erscheint nur in der Menüleiste, nicht im Dock.

**Linux:** Unter Debian, Ubuntu, Linux Mint und ähnlichen `streamxtras_<Version>_amd64.deb` installieren (z. B. `sudo apt install ./streamxtras_1.3.0_amd64.deb`), unter Fedora, openSUSE und ähnlichen `streamxtras-<Version>-1.x86_64.rpm` (z. B. `sudo dnf install ./streamxtras-1.3.0-1.x86_64.rpm`). Beide tragen StreamXtras ins Anwendungsmenü ein und empfehlen `espeak-ng` für die Sprachausgabe. Sie brauchen glibc 2.35 oder neuer (z. B. Ubuntu 22.04, Debian 12, Fedora 36). Für andere Distributionen `…-linux-x64.tar.gz` in einen beliebigen Ordner entpacken; der Ordner `web` muss neben dem Programm bleiben.

Die Anwendung ist nicht signiert, deshalb warnt das System beim ersten Start eventuell:
- **Windows:** SmartScreen → „Weitere Informationen“ → „Trotzdem ausführen“
- **macOS:** Die App ist nicht von Apple beglaubigt. Beim ersten Start verweigert macOS das Öffnen; dann unter Systemeinstellungen → Datenschutz & Sicherheit „Dennoch öffnen“ wählen (bei älteren Versionen: Rechtsklick auf die App → „Öffnen“). Das ist nur einmal nötig.
- **Linux:** `streamxtras` starten (kleingeschrieben, wie dort für Befehle üblich). Das Tray-Icon braucht einen Desktop mit StatusNotifierItem-Unterstützung (KDE Plasma oder GNOME mit AppIndicator-Erweiterung); die Sprachausgabe braucht `espeak-ng`

Bei den portablen Archiven für den automatischen Start eine Verknüpfung in den Autostart legen (Windows: Win+R, `shell:startup` eingeben). Zu jedem Download gibt es eine `.sha256`-Datei, um ihn zu prüfen. Änderungen stehen im [Changelog](CHANGELOG.md).

#### Installer-Parameter
| Parameter | Wirkung |
|---|---|
| `/CURRENTUSER` | Nur für den aktuellen Benutzer installieren (Standard) |
| `/ALLUSERS` | Für alle Benutzer installieren (fragt nach Administratorrechten) |
| `/DIR="C:\Pfad"` | Installationsordner |
| `/SILENT`, `/VERYSILENT` | Ohne Assistent (mit oder ohne Fortschrittsfenster) |
| `/SUPPRESSMSGBOXES` | Keine Meldungsfenster bei stiller Installation |
| `/TASKS="desktopicon,autostart"` | Gewählte Optionen; `desktopicon` legt eine Desktop-Verknüpfung an, `autostart` startet StreamXtras für den installierenden Benutzer mit Windows. Ohne den Parameter sind beide aus |
| `/NOICONS` | Kein Startmenü-Eintrag |
| `/LOG="C:\Pfad\setup.log"` | Protokolldatei schreiben |

Beispiel: `StreamXtras-1.1.0-windows-x64-setup.exe /VERYSILENT /SUPPRESSMSGBOXES /TASKS="autostart"`

Einstellungen und Overlays gelten pro Benutzer und werden vom Installer nicht gesetzt. Die Deinstallation entfernt Programm, Verknüpfungen und Autostart-Eintrag, lässt Einstellungen und hochgeladene Dateien in `%APPDATA%\StreamXtras` und den Twitch-Login in `%LOCALAPPDATA%\StreamXtras` aber stehen.

### Bedienung
1. Companion-App starten. Beim ersten Start öffnet sich die Einstellungsseite im Browser, danach per Klick auf das Tray-Icon.
2. Auf der Einstellungsseite mit Twitch anmelden (nötig für Alerts, Ziele, letzte Ereignisse und alle Badges) und im Chatbox-Tab den Kanal prüfen.
3. Die URL eines Overlays aus seinem Tab kopieren (z. B. `http://127.0.0.1:47820/chatbox/`) und in OBS als Browserquelle hinzufügen, **Lokale Datei** nicht anhaken. Breite und Höhe wie auf der Einstellungsseite wählen.

#### Twitch-Login
Twitch öffnet sich mit bereits eingetragenem Code, du bestätigst, fertig. Der Login gewährt nur Lesezugriff (Bits, Kanalpunkte-Einlösungen, Abos, Follower, Chat-Benachrichtigungen für Abo-Stufen und Nachrichten, Creator-Ziele), wird automatisch erneuert und bleibt gültig, solange die Anwendung mindestens alle 30 Tage einmal läuft. Bittet die Einstellungsseite nach einem Update um eine neue Anmeldung, braucht eine neue Funktion eine weitere Berechtigung.

Release-Builds enthalten die Client-ID dieses Projekts. Um eine eigene Twitch-Anwendung zu nutzen (oder beim Selbstbauen), unter [dev.twitch.tv](https://dev.twitch.tv/console) eine Anwendung mit Client-Typ **Öffentlich** und Weiterleitungs-URL `http://localhost` registrieren und ihre Client-ID in die `config.json` eintragen:

```json
{ "twitchClientId": "deine-client-id" }
```

#### Chatbox
Alle Einstellungen werden auf der Einstellungsseite mit Live-Vorschau bearbeitet: Kanal, Anzahl der Nachrichten, Ausblenden nach Zeit, Animation, Position, Schrift, Größe, Farben, Hintergrund der Nachrichten, Abstand, Emote-Größe, Badges, Drittanbieter-Badges, lesbare Namensfarben, Emote-Anbieter, Filter, geteilter Chat (Streamer-Icons, Nachrichten aus Partnerkanälen) und die Größe der Browserquelle. Gespeicherte Änderungen wirken sofort in geöffneten Chatboxen; nur ein neuer Kanal, andere Drittanbieter-Badges oder andere Emote-Anbieter laden sie neu.

Filter blenden Nachrichten von gewählten Bots (Nightbot, StreamElements, Streamlabs, Moobot, Fossabot, WizeBot, Sery_Bot, SoundAlerts, KofiStreamBot, StreamStickers), vom Streamer, von weiteren eingetragenen Konten (z. B. dem Konto deines Streamer.bot) und Nachrichten mit gesperrten Wörtern aus. Ein `*` am Wortende trifft auch längere Wörter.

Drittanbieter-Badges von 7TV, BetterTTV, FrankerFaceZ und Chatterino sind standardmäßig aus und lassen sich einzeln einschalten.

URL-Parameter überschreiben die gespeicherten Einstellungen für eine einzelne Browserquelle, z. B. `?channel=andererkanal&fontSize=24`. Die Parameternamen sind die Schlüssel im Abschnitt `chatbox` der `config.json`. Nutzer, die nie eine Namensfarbe gewählt haben, bekommen statt einer zufälligen eine feste Farbe aus Twitchs Palette, abhängig von ihrer Nutzer-ID.

#### Alertbox
Die Alertbox zeigt immer einen Alert an, weitere warten in einer Warteschlange. Alerts gelten immer für den angemeldeten Kanal. Die Liste links wechselt zwischen den allgemeinen Einstellungen und den Alert-Typen; die Checkbox neben einem Typ schaltet ihn ein oder aus. Jeder Typ hat dieselben Optionen: Text mit Platzhaltern (`{name}`, `{amount}` für Monate, Geschenkabos, Bits oder Zuschauer, `{tier}`, `{message}`), Bild oder Video, stattdessen das Profilbild des Nutzers, Sound, Dauer und Sprachausgabe. Videos laufen bis zum Ende, mit eigenem Ton.

Varianten ersetzen diese Optionen für einzelne Alerts, z. B. für genau 67 Bits, ab 500 Bits, für eine Abo-Stufe oder für den Raid eines bestimmten Streamers. Es gilt die erste passende Variante. In der Testzeile unter der Vorschau trägst du Anzahl, Stufe, Twitch-Namen und Nachricht ein: „In der Vorschau zeigen“ spielt den Alert in der Vorschau ab, „An OBS senden“ in jeder geöffneten Alertbox. Wer den Sound in OBS mischen möchte, aktiviert in der Browserquelle „Audio über OBS steuern“.

Die Zeile „Live“ steuert alle geöffneten Alertboxen: den letzten echten Alert wiederholen, den gerade gezeigten Alert überspringen (z. B. bei einem Raid) oder Alerts pausieren, z. B. für Aufnahmen. Während der Pause warten neue Alerts in der Warteschlange, und ein Banner auf jedem Tab der Einstellungsseite zeigt das an. Ein Neustart der Companion-App beendet die Pause.

Sollen in einer Browserquelle nur bestimmte Alert-Typen erscheinen, hängst du sie an die Adresse an, z. B. `http://127.0.0.1:47820/alertbox/?types=follow,raid`. Verfügbare Typen: `follow`, `sub`, `gift`, `cheer`, `raid`.

Die Sprachausgabe ist standardmäßig aus und wird je Alert-Typ eingeschaltet, mit einem Mindestwert für Geschenkabos und Cheers und einer Auswahl der Stufen bei Abos. Stimme, Lautstärke und maximale Länge stellst du unter Allgemein ein. Cheer-Emotes wie `Cheer100` werden vor dem Vorlesen entfernt.

Hochgeladene Dateien (MP3, OGG, WAV, PNG, GIF, WebP, JPEG, MP4, WebM, bis 50 MB) liegen im Ordner `media` im Konfigurationsordner. Der Dateityp wird am Inhalt erkannt; SVG-Dateien werden nicht angenommen.

#### Ziele, letzte Ereignisse und Top-Emotes
- Ziele: `http://127.0.0.1:47820/goal/?goal=followers` oder `?goal=subs`. Jedes Ziel nutzt entweder das auf der Einstellungsseite eingetragene Ziel oder das aktive Ziel aus deinem Twitch-Dashboard, das auch Moderatoren setzen können und das sich live aktualisiert.
- Letzte Ereignisse: `http://127.0.0.1:47820/recent/?type=follow` (auch `sub`, `gift`, `cheer`, `raid`). Test-Alerts werden nicht aufgenommen.
- Top-Emotes: `http://127.0.0.1:47820/topemotes/` zählt jedes Emote einmal pro Nachricht, ab dem Laden der Browserquelle.

#### Sprachen
Die Einstellungsseite, die Diagnoseseite und das Tray-Menü gibt es in mehreren Sprachen, siehe [LANGUAGES.md](LANGUAGES.md). Standardmäßig folgt StreamXtras der Anzeigesprache deines Systems; die Auswahl oben rechts auf der Einstellungsseite legt sie fest. Dialekte und Spaßsprachen gibt es nur dort. Das Tray-Menü wechselt nach einem Neustart von StreamXtras. Texte, die im Stream erscheinen, etwa die Alert-Texte, sind Einstellungen und bleiben so, wie du sie eingetragen hast.

Alle Übersetzungen wurden von Claude (KI) erzeugt; geprüfte Dateien nennen die prüfende Person. Korrekturen sind als Issue oder Pull Request willkommen. Um eine eigene Übersetzung auszuprobieren, kopiere `web/lang/en.lang` nach `lang/<code>.lang` im Einstellungsordner (Windows: `%APPDATA%\StreamXtras\lang`) und übersetze die Texte; fehlende Texte fallen auf Englisch zurück.

#### Updates
Beim Öffnen der Einstellungsseite prüft die Companion-App höchstens einmal am Tag, ob es ein neueres Release gibt, und zeigt dann neben der Version einen Link dorthin. Es wird nichts automatisch heruntergeladen oder installiert. „Nach Updates suchen“ unten auf der Einstellungsseite schaltet die Prüfung ab (`"checkForUpdates": false` in der `config.json`); dann geht keine Anfrage an GitHub.

### Funktionsweise
Die Companion-App ist ein kleines Rust-Programm mit Tray-Icon und einem Webserver, der nur auf `127.0.0.1` lauscht (Port 47820). Er liefert die Overlays und die Einstellungsseite aus seinem Ordner `web` aus; OBS zeigt die Overlays als Browserquellen. Einstellungen gehen beim Ändern direkt an geöffnete Overlays, OBS muss sie also nie neu laden.

Chatbox und Top-Emotes verbinden sich selbst mit dem Twitch-Chat, anonym und nur lesend. Mit dem Twitch-Login empfängt die Companion-App Follows, Abos, Geschenkabos, Cheers, Raids und Zieländerungen über Twitch EventSub und gibt sie an die Overlays weiter. Die Sprachausgabe nutzt die Sprachausgabe des Betriebssystems (Windows-Stimmen, `say` unter macOS, `espeak-ng` unter Linux).

Alle Daten bleiben in den Ordnern deines Benutzerkontos. Unter Windows liegt alles, was dir gehört und mit deinem Profil mitwandern darf, in `%APPDATA%\StreamXtras`, alles an diesen Rechner Gebundene in `%LOCALAPPDATA%\StreamXtras`. Unter macOS (`~/Library/Application Support/StreamXtras`) und Linux (`~/.config/streamxtras`) liegt alles in einem Ordner.

| Datei | Inhalt | Ordner unter Windows |
|---|---|---|
| `config.json` | Einstellungen aller Overlays, die Sprache, der Port und die Update-Prüfung | `%APPDATA%` |
| `history.json` | Die letzten 20 Ereignisse je Typ für die letzten Ereignisse | `%APPDATA%` |
| `media/` | Deine hochgeladenen Bilder, Videos und Sounds | `%APPDATA%` |
| `lang/` | Deine eigenen Sprachdateien (optional) | `%APPDATA%` |
| `twitch-token.json` | Twitch-Login (Zugriffs- und Erneuerungstoken) | `%LOCALAPPDATA%` |
| `update-check.json` | Zeitpunkt und Ergebnis der letzten Update-Prüfung | `%LOCALAPPDATA%` |

### Datenschutz
StreamXtras hat keine Telemetrie und keinen eigenen Server. Außer mit der Companion-App auf deinem Rechner verbinden sich Einstellungsseite und Overlays nur mit den Diensten in dieser Tabelle; die Companion-App selbst nur mit Twitch und GitHub. Diese Netzwerkzugriffe gibt es:

| Zugriff | Wann | Gesendet | Abgerufen |
|---|---|---|---|
| Twitch-Chat (`irc-ws.chat.twitch.tv`) | Chatbox, Top-Emotes, Diagnose | Der Kanalname, anonym | Chatnachrichten des Kanals |
| APIs von 7TV, BetterTTV, FrankerFaceZ | Chatbox und Top-Emotes (je Anbieter abschaltbar), Diagnose (globale Emotes) | Die Twitch-ID des Kanals | Emote-Listen |
| Emote-, Badge- und Profilbilder (Twitch, 7TV, BetterTTV, FrankerFaceZ, Chatterino) | Sobald ein Bild angezeigt wird | Die Bildadresse, ohne Referrer | Das Bild |
| Listen der Drittanbieter-Badges (BetterTTV, FrankerFaceZ, Chatterino, 7TV) | Nur wenn eingeschaltet, standardmäßig aus | 7TV: die Twitch-ID jedes Chatters | Badge-Listen |
| Twitch-Login und -API (`id.twitch.tv`, `api.twitch.tv`, `eventsub.wss.twitch.tv`) | Nur mit Anmeldung | Dein Login-Token, deine Kanal-ID, die IDs der angezeigten Nutzer und in der Testzeile eingetragene Twitch-Namen | Badges, Profilbilder, Cheermotes, Follower- und Abo-Zahlen, Ziele und Live-Ereignisse |
| GitHub-Releases (`api.github.com`) | Höchstens einmal am Tag beim Öffnen der Einstellungsseite; unten auf der Einstellungsseite abschaltbar | Eine Anfrage ohne persönliche Daten | Die neueste Versionsnummer und ihr Link |

Das Twitch-Token verlässt die Companion-App nur in Richtung Twitch. Ohne Twitch-Login bleiben nur der anonyme Chat, die Emote-Anbieter, die Emote- und Badge-Bilder, die Drittanbieter-Badges, wenn eingeschaltet, und die Update-Prüfung, wenn nicht abgeschaltet.

<!-- web:skip -->

### Bauen
Voraussetzung sind [Node.js](https://nodejs.org/) (LTS) für die Overlays und [Rust](https://www.rust-lang.org/) (stable) für die Companion-App. Die einzigen Node-Abhängigkeiten sind Entwicklungswerkzeuge: der TypeScript-Compiler und Biome.

```
npm install
npm run watch
```

`npm run watch` übersetzt `src/` bei jeder Änderung nach `web/scripts/`. In einem zweiten Terminal die Companion-App starten, die in Debug-Builds `web/` aus dem Repo ausliefert:

```
cd companion
cargo run
```

In Windows PowerShell mit restriktiver Ausführungsrichtlinie `npm.cmd` statt `npm` verwenden.

Tests: `npm test` für die Overlays, `cargo test` in `companion/` für die Companion-App. `npm run check` prüft Formatierung und Lint der TypeScript-, CSS- und HTML-Dateien mit Biome, `npm run format` korrigiert sie. Die Diagnoseseite (`/diagnostics/`) prüft die Emote-APIs und die anonyme Verbindung zum Twitch-Chat. Die mitgelieferten Sounds erzeugt `tools/generate-sounds.js`, die mitgelieferten Bilder sind einfache SVG-Dateien in `web/assets/images`.

Die Icons in [`assets/icons`](assets/icons) (ICO und PNG in allen gängigen Größen) entstehen aus `icon.svg` mit [`render-icons.mjs`](https://github.com/TripleT3005/TripleT3005/blob/main/scripts/render-icons.mjs), das Node.js und Edge oder Chrome braucht: `node render-icons.mjs assets/icons`. Companion, Setup, Linux- und macOS-Pakete, das Favicon der Webseiten und die Release-Ankündigung nehmen ihr Icon von dort.

Releases: Eine neue Version in `companion/Cargo.toml`, `package.json` und `package-lock.json` (die CI prüft, dass alle und der neueste Changelog-Abschnitt übereinstimmen) zusammen mit einem Abschnitt dafür in der [CHANGELOG.md](CHANGELOG.md) erzeugt beim Merge in `main` ein Release; der Changelog-Abschnitt wird zu den Release-Notizen. Die Repository-Adresse steht nur als `repository` in `companion/Cargo.toml`; Programm, Installer und Linux-Pakete übernehmen sie von dort, und `cargo test --test version` prüft das. Versionen `0.x` und Versionen mit Zusatz wie `1.1.0-beta.1` erscheinen als Vorabversion. Jede Release-Datei bekommt eine `.sha256`-Datei und einen Herkunftsnachweis, prüfbar mit `gh attestation verify DATEI --repo TripleT3005/StreamXtras`. Der Linux-Build läuft unter Ubuntu 22.04 und prüft, dass das Programm höchstens glibc 2.35 braucht. Pull Requests, die den Release-Workflow, den Installer oder `build.rs` ändern, bauen und packen alles zur Probe, ohne zu veröffentlichen. Der Release-Workflow braucht das Repository-Secret `TWITCH_CLIENT_ID`; `VT_API_KEY` (VirusTotal) und `DISCORD_WEBHOOK` (Release-Ankündigung auf Discord) sind optional. Versionsabfrage, Changelog- und Lizenzprüfung, Linux-Pakete, Installer und Veröffentlichung nutzen die zentralen Actions aus [TripleT3005/TripleT3005](https://github.com/TripleT3005/TripleT3005/tree/main/actions).

Dependabot-Updates von Komponenten, die in der Companion-App stecken, kommen nicht einzeln in den Changelog, sondern gesammelt in den Abschnitt der nächsten Version, auf Englisch und Deutsch, z. B. `Fremdkomponenten aktualisiert: ureq 3.5.1.` [`dependency_updates.py`](https://github.com/TripleT3005/TripleT3005/blob/main/scripts/dependency_updates.py) listet sie seit dem letzten Release auf und schlägt den Eintrag vor: `python dependency_updates.py --manifest-path companion/Cargo.toml` im Repository. Der Release-Workflow schlägt fehl, wenn eines davon im Abschnitt der neuen Version fehlt.

<!-- /web:skip -->

### Lizenz
[MIT](LICENSE)

Release-Pakete, Installer und Linux-Pakete enthalten `THIRD-PARTY-LICENSES.txt` mit den Lizenzen aller Fremdkomponenten, die in der Companion-App stecken; die Overlays enthalten keinen fremden Code. Die CI schlägt fehl, wenn eine Abhängigkeit eine Lizenz verwendet, die nicht auf der Liste erlaubter Lizenzen in [`third_party_licenses.py`](https://github.com/TripleT3005/TripleT3005/blob/main/scripts/third_party_licenses.py) steht. Die Liste entsteht mit Python 3 (nur Standardbibliothek), z. B. mit `python third_party_licenses.py --manifest-path companion/Cargo.toml --rust-std --output THIRD-PARTY-LICENSES.txt` im Repository; der Windows-Installer braucht diese Datei.
