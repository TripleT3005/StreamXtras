# Changelog

All notable changes to StreamXtras, grouped by version in the style of [Keep a Changelog](https://keepachangelog.com/). The section of each version is used as its release notes. Changes on `dev` that are not released yet are collected under [Unreleased] and move into the section of the next version.

Alle wichtigen Änderungen an StreamXtras, gegliedert nach Version im Stil von [Keep a Changelog](https://keepachangelog.com/de/). Der Abschnitt einer Version wird als ihre Release-Notizen verwendet. Änderungen auf `dev`, die noch nicht veröffentlicht sind, stehen unter [Unreleased] und wandern mit der nächsten Version in deren Abschnitt.

## [Unreleased]

## [1.5.1] - 2026-12-27

### English

#### Changed
- Updated third-party components: tray-icon 0.29.0 with muda 0.22.3, ureq 3.6.1. On Windows, the companion app no longer keeps using processor time after the mouse pointer has hovered over its tray icon.

#### Security
- Linux: updated rustix to 1.1.7, which fixes three security advisories rated low.

### Deutsch

#### Geändert
- Fremdkomponenten aktualisiert: tray-icon 0.29.0 mit muda 0.22.3, ureq 3.6.1. Unter Windows braucht die Companion-App keine Rechenzeit mehr, nachdem der Mauszeiger über ihrem Tray-Icon war.

#### Sicherheit
- Linux: rustix auf 1.1.7 aktualisiert; das behebt drei niedrig eingestufte Sicherheitsmeldungen.

## [1.5.0] - 2026-12-13

### English

#### Added
- If StreamXtras cannot start, a message explains why, for example an error in config.json with line and column or a port used by another program.
- The update check can be turned off with "Check for updates" at the bottom of the settings page; then no request goes to GitHub.

#### Changed
- The Twitch login no longer asks for permission to read channel point redemptions, which StreamXtras did not use. Existing logins keep working.

#### Fixed
- Overlays and the settings page fetch their state again when the connection to the companion app comes back, so a paused alert box no longer stays paused after the companion app restarts.
- More than six overlays can be open at the same time: a seventh browser source loads again, and the alert box keeps loading its sounds and images.
- With the position "Top", a full chat box shows the newest messages instead of the oldest.
- After logging in to Twitch again, for example when an update needs a new permission, alerts and goals are subscribed again right away instead of only after a restart.
- Error messages of the companion app on the settings page (Twitch login, replaying an alert, unsupported uploads) appear in the chosen language.
- Failed requests on the settings page, for example a failed upload, are reported in the chosen language instead of with an English HTTP status.
- The Twitch account on the settings page also shows the current login after the companion app restarts, instead of an outdated device code.
- If the browser cannot be opened on the first start, for example on Linux without xdg-utils, the companion app keeps running instead of quitting.

#### Security
- Other websites open in the same browser can no longer make the companion app send requests to Twitch with your login, for example through an embedded image, which could use up the Twitch request limit. The companion app now refuses requests to its interface that the browser marks as coming from another site.
- Updated *serde_json* in the companion app to 1.0.157, which fixes a crash on specially crafted JSON (RUSTSEC-2026-0650), such as a request to its local interface.
- The companion app now offers the hybrid post-quantum key exchange X25519MLKEM768 in its connections to Twitch and GitHub. With a server that supports it, a recorded connection is protected against being decrypted later with a quantum computer. For this, it now takes its TLS cryptography from *aws-lc-rs* instead of *ring*. The other libraries of the companion app are updated as well.

### Deutsch

#### Neu
- Kann StreamXtras nicht starten, erklärt eine Meldung den Grund, z. B. einen Fehler in der config.json mit Zeile und Spalte oder einen von einem anderen Programm belegten Port.
- Die Update-Prüfung lässt sich unten auf der Einstellungsseite mit „Nach Updates suchen“ abschalten; dann geht keine Anfrage an GitHub.

#### Geändert
- Der Twitch-Login fragt nicht mehr nach der Berechtigung, Kanalpunkte-Einlösungen zu lesen; StreamXtras hat sie nicht genutzt. Bestehende Logins bleiben gültig.

#### Behoben
- Overlays und Einstellungsseite holen ihren Zustand neu, sobald die Verbindung zur Companion-App wieder steht. Eine pausierte Alertbox bleibt nach einem Neustart der Companion-App nicht mehr pausiert.
- Mehr als sechs Overlays können gleichzeitig offen sein: Eine siebte Browserquelle lädt wieder, und die Alertbox lädt weiter ihre Sounds und Bilder.
- Bei der Position „Oben“ zeigt eine volle Chatbox die neuesten Nachrichten statt der ältesten.
- Nach einer erneuten Twitch-Anmeldung, etwa wenn ein Update eine neue Berechtigung braucht, werden Alerts und Ziele sofort neu abonniert statt erst nach einem Neustart.
- Fehlermeldungen der Companion-App auf der Einstellungsseite (Twitch-Login, Alert wiederholen, nicht unterstützte Uploads) erscheinen in der gewählten Sprache.
- Fehlgeschlagene Anfragen auf der Einstellungsseite, z. B. ein gescheiterter Upload, werden in der gewählten Sprache gemeldet statt mit einem englischen HTTP-Status.
- Auch das Twitch-Konto auf der Einstellungsseite zeigt nach einem Neustart der Companion-App den aktuellen Anmeldestand statt eines veralteten Gerätecodes.
- Lässt sich beim ersten Start der Browser nicht öffnen, z. B. unter Linux ohne xdg-utils, läuft die Companion-App weiter, statt sich zu beenden.

#### Sicherheit
- Andere Websites im selben Browser können die Companion-App nicht mehr dazu bringen, mit deiner Anmeldung Anfragen an Twitch zu senden, z. B. über ein eingebettetes Bild; das konnte das Anfragelimit von Twitch aufbrauchen. Die Companion-App lehnt Anfragen an ihre Schnittstelle jetzt ab, wenn der Browser sie als Anfrage einer anderen Website kennzeichnet.
- *serde_json* in der Companion-App auf 1.0.157 aktualisiert, das einen Absturz bei präpariertem JSON behebt (RUSTSEC-2026-0650), etwa bei einer Anfrage an ihre lokale Schnittstelle.
- Die Companion-App bietet in ihren Verbindungen zu Twitch und GitHub jetzt den hybriden Post-Quanten-Schlüsselaustausch X25519MLKEM768 an. Mit einem Server, der ihn unterstützt, ist eine mitgeschnittene Verbindung davor geschützt, später mit einem Quantencomputer entschlüsselt zu werden. Dafür nimmt sie die Kryptografie für TLS jetzt aus *aws-lc-rs* statt aus *ring*. Die übrigen Bibliotheken der Companion-App sind ebenfalls aktualisiert.

## [1.4.5] - 2026-12-07

### English

#### Changed
- On Windows, the companion no longer needs the Visual C++ Redistributable, because the C runtime is now built in.

#### Fixed
- The Twitch login no longer expires mid-stream when the companion app renews it from several places at the same time.
- After a connection drop, alerts reconnect within seconds again instead of waiting up to two minutes when earlier drops happened during the same run.
- The list of recent events is no longer lost when the companion app is closed or crashes while saving it.
- A browser source that stops reading (for example frozen in OBS) no longer holds up the companion app for good: its connection is closed after 30 seconds without progress instead of collecting every further event for it in memory.
- The memory for Twitch data such as user profiles and badges stays within its limit of 500 entries in long streams with many viewers, and loading badges no longer throws out user profiles that are still valid.
- A short outage or rate limit at Twitch while the companion app renews the login no longer logs you out; the companion app keeps the login and tries again 30 seconds later. Logging in also keeps waiting instead of failing on such an error.
- On Windows without a Twitch login, the update check is saved again, so the companion app asks GitHub at most once a day instead of every time the settings page opens.
- An overlay address without the closing slash, such as `/goal?goal=subs`, keeps its parameters when the companion app forwards it to `/goal/`, so the overlay shows what the address asks for.
- When an uploaded file has an unsupported format, the error message now also lists MP4 and WebM among the supported formats.
- Alerts no longer stop until the next restart when connecting to Twitch hangs, for example behind a captive portal or on a half-open connection; the companion app gives up after a few seconds and tries again.
- Smaller internal fixes: if the speech audio of an alert cannot be played, for example because autoplay is blocked, its memory is released right away, and every answer of the companion app carries the right HTTP status text, such as `409 Conflict` instead of `409 Internal Server Error`.
- Uploading a file larger than 50 MB on the settings page now says that the file is too large and names the limit, instead of only showing "Failed to fetch". Other requests that are too large also get a readable answer instead of a dropped connection.

#### Security
- The companion app checks the origin of every changing request in one place, so new settings and actions are protected against other websites automatically.
- On Windows, the companion app loads the system libraries it depends on only from the Windows system folder, not from its own folder.
- Addresses with an empty path segment such as `//settings` are answered with "Not found" instead of a redirect to `//settings/`, which browsers read as a link to another host named `settings`.
- The overlays and the settings page only run scripts that the companion app itself serves. Should a chat message or Twitch data ever slip code into a page, the browser refuses to run it.
- On Linux and macOS, the files with the Twitch login and the settings are readable only by your user from the moment they are written, and a newly created settings folder is closed to other users as well.
- When Twitch moves the alert connection to another server, the companion app only follows to encrypted addresses at twitch.tv.
- Other websites can no longer make the companion app read up to 50 MB per request: the large limit now applies only to media uploads from the settings page, everything else is refused above 64 KB.

### Deutsch

#### Geändert
- Unter Windows braucht die Companion-App das Visual C++ Redistributable nicht mehr, weil die C-Laufzeit jetzt eingebaut ist.

#### Behoben
- Der Twitch-Login läuft nicht mehr mitten im Stream ab, wenn die Companion-App ihn an mehreren Stellen gleichzeitig erneuert.
- Nach einem Verbindungsabbruch verbinden sich die Alerts wieder innerhalb von Sekunden, statt bis zu zwei Minuten zu warten, wenn es seit dem Start schon frühere Abbrüche gab.
- Die Liste der letzten Ereignisse geht nicht mehr verloren, wenn die Companion-App beim Speichern beendet wird oder abstürzt.
- Eine Browserquelle, die nichts mehr liest (z. B. eingefroren in OBS), hält die Companion-App nicht mehr dauerhaft auf: Nach 30 Sekunden ohne Fortschritt wird ihre Verbindung beendet, statt dass sich alle weiteren Ereignisse für sie im Speicher ansammeln.
- Der Zwischenspeicher für Twitch-Daten wie Nutzerprofile und Abzeichen bleibt auch in langen Streams mit vielen Zuschauern bei höchstens 500 Einträgen, und das Laden von Abzeichen wirft keine noch gültigen Nutzerprofile mehr hinaus.
- Eine kurze Störung oder ein Anfragelimit bei Twitch während der Erneuerung des Logins meldet nicht mehr ab; die Companion-App behält den Login und versucht es 30 Sekunden später erneut. Auch die Anmeldung wartet bei einem solchen Fehler weiter, statt abzubrechen.
- Unter Windows ohne Twitch-Login wird die Update-Prüfung wieder gespeichert, sodass die Companion-App GitHub höchstens einmal am Tag fragt statt bei jedem Öffnen der Einstellungsseite.
- Eine Overlay-Adresse ohne abschließenden Schrägstrich wie `/goal?goal=subs` behält ihre Parameter, wenn die Companion-App sie auf `/goal/` weiterleitet, sodass das Overlay zeigt, was die Adresse verlangt.
- Bei einer hochgeladenen Datei in einem nicht unterstützten Format nennt die Fehlermeldung jetzt auch MP4 und WebM als unterstützte Formate.
- Die Alerts bleiben nicht mehr bis zum nächsten Neustart aus, wenn der Verbindungsaufbau zu Twitch hängt, etwa hinter einem Captive Portal oder bei einer halb offenen Verbindung; die Companion-App gibt nach einigen Sekunden auf und versucht es erneut.
- Kleinere interne Korrekturen: Lässt sich die Sprachausgabe eines Alerts nicht abspielen, etwa weil Autoplay blockiert ist, wird ihr Speicher sofort freigegeben, und jede Antwort der Companion-App trägt den passenden HTTP-Statustext, etwa `409 Conflict` statt `409 Internal Server Error`.
- Wer auf der Einstellungsseite eine Datei über 50 MB hochlädt, erfährt jetzt, dass die Datei zu groß ist und wo die Grenze liegt, statt nur „Failed to fetch“ zu sehen. Auch andere zu große Anfragen bekommen eine lesbare Antwort statt eines Verbindungsabbruchs.

#### Sicherheit
- Die Companion-App prüft die Herkunft jeder ändernden Anfrage an einer Stelle, sodass neue Einstellungen und Aktionen automatisch vor fremden Webseiten geschützt sind.
- Unter Windows lädt die Companion-App die Systembibliotheken, von denen sie abhängt, nur aus dem Windows-Systemordner, nicht aus ihrem eigenen Ordner.
- Adressen mit leerem Pfadabschnitt wie `//settings` werden mit „Not found“ beantwortet statt mit einer Weiterleitung nach `//settings/`, die Browser als Link auf einen anderen Host namens `settings` lesen.
- Die Overlays und die Einstellungsseite führen nur Skripte aus, die die Companion-App selbst ausliefert. Gelangt über eine Chatnachricht oder Twitch-Daten doch einmal Code in eine Seite, führt der Browser ihn nicht aus.
- Unter Linux und macOS sind die Dateien mit dem Twitch-Login und den Einstellungen vom ersten Moment des Schreibens an nur für deinen Benutzer lesbar, und ein neu angelegter Einstellungsordner ist für andere Benutzer ebenfalls gesperrt.
- Verlegt Twitch die Alert-Verbindung auf einen anderen Server, folgt die Companion-App nur verschlüsselten Adressen bei twitch.tv.
- Fremde Webseiten können die Companion-App nicht mehr bis zu 50 MB je Anfrage einlesen lassen: Das große Limit gilt jetzt nur für Medien-Uploads aus der Einstellungsseite, alles andere wird über 64 KB abgelehnt.

## [1.4.4] - 2026-12-05

### English

#### Changed
- The settings page loads the list of languages faster.

#### Fixed
- The `.rpm` marks the license texts as licenses, so they stay installed on systems that skip documentation.

### Deutsch

#### Geändert
- Die Einstellungsseite lädt die Liste der Sprachen schneller.

#### Behoben
- Das `.rpm` kennzeichnet die Lizenztexte als Lizenzen, sodass sie auch auf Systemen installiert bleiben, die keine Dokumentation installieren.

## [1.4.3] - 2026-12-05

### English

#### Added
- Every release file comes with a build provenance attestation, verifiable with `gh attestation verify`.

#### Changed
- The Linux packages and the Linux archive run on older distributions too (glibc 2.35 or newer, e.g. Ubuntu 22.04, Debian 12, Fedora 36); the `.deb` takes its library dependencies from the program.
- The setup shows the version without a fourth digit in its file properties.
- The diagnostics page checks 7TV, BetterTTV and FrankerFaceZ with the same code as the overlays and counts the global emotes they actually show, without modifiers and hidden emotes.
- Updated third-party components: `windows` 0.101.0, `windows-sys` 0.101.0.

#### Fixed
- StreamXtras appears only once in the Linux application menu.

#### Security
- The companion app reads requests with the widely used `httparse` parser and rejects requests with a repeated `Host`, `Origin`, `Content-Type` or `Content-Length` header or a chunked body.

### Deutsch

#### Neu
- Jede Release-Datei hat einen Herkunftsnachweis, prüfbar mit `gh attestation verify`.

#### Geändert
- Linux-Pakete und Linux-Archiv laufen auch auf älteren Distributionen (glibc 2.35 oder neuer, z. B. Ubuntu 22.04, Debian 12, Fedora 36); das `.deb` übernimmt seine Bibliotheksabhängigkeiten aus dem Programm.
- Das Setup zeigt in seinen Dateieigenschaften die Version ohne vierte Stelle.
- Die Diagnoseseite prüft 7TV, BetterTTV und FrankerFaceZ mit demselben Code wie die Overlays und zählt die globalen Emotes, die dort tatsächlich erscheinen, ohne Modifier und versteckte Emotes.
- Fremdkomponenten aktualisiert: `windows` 0.101.0, `windows-sys` 0.101.0.

#### Behoben
- StreamXtras erscheint im Linux-Anwendungsmenü nur noch einmal.

#### Sicherheit
- Die Companion-App liest Anfragen mit dem verbreiteten Parser `httparse` und lehnt Anfragen mit doppeltem `Host`-, `Origin`-, `Content-Type`- oder `Content-Length`-Header oder mit Chunked-Body ab.

## [1.4.2] - 2026-11-24

### English

#### Added
- Release packages, the setup and the Linux packages include the licenses of all third-party components in `THIRD-PARTY-LICENSES.txt`.

#### Changed
- Updated third-party components: ureq 3.5.2.

### Deutsch

#### Neu
- Release-Pakete, Setup und Linux-Pakete enthalten die Lizenzen aller Fremdkomponenten in `THIRD-PARTY-LICENSES.txt`.

#### Geändert
- Fremdkomponenten aktualisiert: ureq 3.5.2.

## [1.4.1] - 2026-11-01

### English

#### Changed
- Program, setup, packages and the favicon of the web pages take their icon in every size from one logo file; it looks the same as before.

### Deutsch

#### Geändert
- Programm, Setup, Pakete und das Favicon der Webseiten beziehen ihr Icon in jeder Größe aus einer einzigen Logo-Datei; es sieht aus wie bisher.

## [1.4.0] - 2026-10-31

### English

#### Added
- The settings page, the diagnostics page and the tray menu are available in 51 languages, including German dialects and a few fun languages. StreamXtras follows the display language of your system, or you choose one at the top right of the settings page.
- Your own translations can be placed in the `lang` folder next to the settings.

### Deutsch

#### Neu
- Die Einstellungsseite, die Diagnoseseite und das Tray-Menü gibt es in 51 Sprachen, darunter deutsche Dialekte und ein paar Spaßsprachen. StreamXtras folgt der Anzeigesprache deines Systems, oder du wählst oben rechts auf der Einstellungsseite eine aus.
- Eigene Übersetzungen können im Ordner `lang` neben den Einstellungen abgelegt werden.

## [1.3.1] - 2026-10-31

### English

#### Changed
- On Windows, the Twitch login and the update check are now stored in `%LOCALAPPDATA%\StreamXtras` instead of the roaming folder, as they belong to this computer. Existing files are moved on the first start, so you stay logged in.

### Deutsch

#### Geändert
- Unter Windows liegen der Twitch-Login und die Update-Prüfung jetzt in `%LOCALAPPDATA%\StreamXtras` statt im Roaming-Ordner, da sie an diesen Rechner gebunden sind. Vorhandene Dateien werden beim ersten Start verschoben, du bleibst also angemeldet.

## [1.3.0] - 2026-10-31

### English

#### Added
- Linux packages: `.deb` for Debian, Ubuntu and similar and `.rpm` for Fedora, openSUSE and similar, with an entry in the application menu, icons and `espeak-ng` as recommended package for text-to-speech.

### Deutsch

#### Neu
- Linux-Pakete: `.deb` für Debian, Ubuntu und ähnliche sowie `.rpm` für Fedora, openSUSE und ähnliche, mit Eintrag im Anwendungsmenü, Icons und `espeak-ng` als empfohlenem Paket für die Sprachausgabe.

## [1.2.1] - 2026-10-31

### English

#### Fixed
- The Windows installer closes a running StreamXtras of the same installation before updating it; before, the update stopped because Windows could not close the tray app.

### Deutsch

#### Behoben
- Der Windows-Installer beendet ein laufendes StreamXtras derselben Installation vor dem Update; bisher brach das Update ab, weil Windows die Tray-App nicht schließen konnte.

## [1.2.0] - 2026-10-31

### English

#### Added
- macOS: StreamXtras is now a real app (`StreamXtras.app` with icon) in a disk image to drag into the Applications folder; it only appears in the menu bar.

#### Removed
- The macOS ZIP archive with the bare program file; the disk image replaces it.

### Deutsch

#### Neu
- macOS: StreamXtras ist jetzt eine richtige App (`StreamXtras.app` mit Icon) in einem Disk-Image zum Ziehen in den Ordner Programme; sie erscheint nur in der Menüleiste.

#### Entfernt
- Das macOS-ZIP-Archiv mit der nackten Programmdatei; das Disk-Image ersetzt es.

## [1.1.1] - 2026-10-31

### English

#### Changed
- The installer no longer creates a desktop shortcut by default.

#### Fixed
- The last page of the installer offers to start StreamXtras instead of promising to open the settings, which only happens on the first start.
- Uninstalling only stops the StreamXtras of that installation, not other copies.

### Deutsch

#### Geändert
- Der Installer legt standardmäßig keine Desktop-Verknüpfung mehr an.

#### Behoben
- Die letzte Seite des Installers bietet an, StreamXtras zu starten, statt das Öffnen der Einstellungen zu versprechen, was nur beim ersten Start passiert.
- Die Deinstallation beendet nur das StreamXtras dieser Installation, nicht andere Kopien.

## [1.1.0] - 2026-10-31

### English

#### Added
- Windows installer: installs for the current user without administrator rights or for all users, with Start menu entry, desktop shortcut and optional start with Windows; silent installation with parameters.
- The Windows program declares per-monitor DPI awareness.

#### Changed
- The Windows archive is now named `…-windows-x64-portable.zip`; the release also contains the changelog.

### Deutsch

#### Neu
- Windows-Installer: installiert für den aktuellen Benutzer ohne Administratorrechte oder für alle Benutzer, mit Startmenü-Eintrag, Desktop-Verknüpfung und optionalem Start mit Windows; stille Installation per Parameter.
- Das Windows-Programm meldet Per-Monitor-DPI-Unterstützung.

#### Geändert
- Das Windows-Archiv heißt jetzt `…-windows-x64-portable.zip`; das Release enthält zusätzlich den Changelog.

## [1.0.1] - 2026-10-26

### English

#### Changed
- The included explosion image is now a cartoon explosion with an outline.

### Deutsch

#### Geändert
- Das mitgelieferte Explosionsbild ist jetzt eine Cartoon-Explosion mit Kontur.

## [1.0.0] - 2026-10-26

### English

#### Added
- Ten included images (heart, star, sparkles, StreamXtras X, crown, gift, explosion, rocket, trophy, confetti) and ten included sounds (chime, pop, bell, coin, level up, fanfare, sparkle, whoosh, bubble, drum hit).
- KofiStreamBot and StreamStickers in the list of bots the chat box can hide.
- When you are logged in and no channel is set for the chat box or the top emotes, the settings page fills in your own channel.

#### Changed
- New default image and sound for subscriptions, gift subs, cheers and raids.
- StreamXtras 1.0.0 is the first regular release; earlier versions were pre-releases.

### Deutsch

#### Neu
- Zehn mitgelieferte Bilder (Herz, Stern, Funkeln, StreamXtras-X, Krone, Geschenk, Explosion, Rakete, Pokal, Konfetti) und zehn mitgelieferte Sounds (Chime, Pop, Bell, Coin, Level up, Fanfare, Sparkle, Whoosh, Bubble, Drum hit).
- KofiStreamBot und StreamStickers in der Liste der Bots, die die Chatbox ausblenden kann.
- Bist du angemeldet und ist für die Chatbox oder die Top-Emotes kein Kanal eingetragen, trägt die Einstellungsseite deinen eigenen Kanal ein.

#### Geändert
- Neues Standardbild und neuer Standardsound für Abos, Geschenkabos, Cheers und Raids.
- StreamXtras 1.0.0 ist das erste reguläre Release; frühere Versionen waren Vorabversionen.

## [0.6.0] - 2026-10-26

### English

#### Added
- Chat box filters: hide messages from chosen bots, from the streamer, from further accounts you enter and messages with blocked words.
- Back link on the diagnostics page.

#### Changed
- Release archives and the program file are named StreamXtras (on Linux the program stays `streamxtras`).
- The settings page and the included heart and sparkles images use the StreamXtras violet instead of Twitch's purple.

### Deutsch

#### Neu
- Chatbox-Filter: Nachrichten von gewählten Bots, vom Streamer, von weiteren eingetragenen Konten und Nachrichten mit gesperrten Wörtern ausblenden.
- Zurück-Link auf der Diagnoseseite.

#### Geändert
- Release-Archive und Programmdatei heißen StreamXtras (unter Linux bleibt das Programm `streamxtras`).
- Die Einstellungsseite und die mitgelieferten Bilder Herz und Funkeln nutzen das StreamXtras-Violett statt des Twitch-Lilas.

## [0.5.0] - 2026-10-26

### English

#### Added
- The settings page shows a link when a newer version is available on GitHub (checked at most once a day).
- Live control of all alert boxes: replay the last alert, skip the current alert, pause and resume alerts, with a banner on every tab while paused.
- Goals can use the active goal from your Twitch creator dashboard, updated live. Log in again once so that StreamXtras may read your goals.

### Deutsch

#### Neu
- Die Einstellungsseite zeigt einen Link, wenn auf GitHub eine neuere Version verfügbar ist (höchstens einmal am Tag geprüft).
- Live-Steuerung aller Alertboxen: letzten Alert wiederholen, aktuellen Alert überspringen, Alerts pausieren und fortsetzen, mit Banner auf jedem Tab während der Pause.
- Ziele können das aktive Ziel aus deinem Twitch-Creator-Dashboard nutzen, live aktualisiert. Melde dich einmal neu an, damit StreamXtras deine Ziele lesen darf.

## [0.4.1] - 2026-10-26

### English

#### Added
- New app icon (a two-tone X in a violet circle) for the tray, the program file and the settings page.
- Version details in the Windows program file.
- The preview warns when the content does not fit the browser source size.

#### Changed
- The diagnostics link opens the diagnostics for your own channel when you are logged in.
- Chat box and alert box share the font, shadow and size settings of the other overlays.

### Deutsch

#### Neu
- Neues App-Icon (ein zweifarbiges X in einem violetten Kreis) für Tray, Programmdatei und Einstellungsseite.
- Versionsdetails in der Windows-Programmdatei.
- Die Vorschau warnt, wenn der Inhalt nicht in die Größe der Browserquelle passt.

#### Geändert
- Der Diagnose-Link öffnet die Diagnose für deinen eigenen Kanal, wenn du angemeldet bist.
- Chatbox und Alertbox teilen sich die Schrift-, Schatten- und Größeneinstellungen der anderen Overlays.

## [0.4.0] - 2026-10-26

### English

#### Added
- Goals overlay with a follower goal and a sub goal (subscribers or sub points).
- Recent events overlay with the latest followers, subs, gift subs, cheers or raids.
- Top emotes overlay with the most used emotes in the chat.
- Optional third-party badges in the chat box from 7TV, BetterTTV, FrankerFaceZ and Chatterino, off by default.

### Deutsch

#### Neu
- Ziele-Overlay mit Follower-Goal und Sub-Goal (Abonnenten oder Sub-Punkte).
- Overlay für die letzten Ereignisse mit den letzten Followern, Abos, Geschenkabos, Cheers oder Raids.
- Top-Emotes-Overlay mit den meistgenutzten Emotes im Chat.
- Optionale Drittanbieter-Badges in der Chatbox von 7TV, BetterTTV, FrankerFaceZ und Chatterino, standardmäßig aus.

## [0.3.0] - 2026-10-26

### English

#### Added
- Alerts for subscriptions, gift subs, cheers and raids in addition to follows, each with its own text, image or video, sound and duration.
- Variants per alert type, e.g. for an exact number of bits, from a number on, a subscription tier or a certain Twitch user.
- Profile picture of the user instead of the image, e.g. for raids.
- Video clips (MP4, WebM) as alert image; uploads up to 50 MB.
- Text-to-speech with the voices of the operating system, per alert type with minimums and tiers.
- Placeholders `{message}` and `{tier}` in alert texts.
- `?types=` in the alert box URL shows only the chosen alert types.

#### Changed
- Subscription tiers and Prime come from Twitch's chat notifications. Log in again once after updating.

#### Security
- The media selection on the settings page only accepts known files.

### Deutsch

#### Neu
- Alerts für Abos, Geschenkabos, Cheers und Raids zusätzlich zu Follows, jeweils mit eigenem Text, Bild oder Video, Sound und Dauer.
- Varianten je Alert-Typ, z. B. für eine genaue Zahl an Bits, ab einer Zahl, eine Abo-Stufe oder einen bestimmten Twitch-Nutzer.
- Profilbild des Nutzers statt des Bildes, z. B. bei Raids.
- Video-Clips (MP4, WebM) als Alert-Bild; Uploads bis 50 MB.
- Sprachausgabe mit den Stimmen des Betriebssystems, je Alert-Typ mit Mindestwerten und Stufen.
- Platzhalter `{message}` und `{tier}` in Alert-Texten.
- `?types=` in der Adresse der Alertbox zeigt nur die gewählten Alert-Typen.

#### Geändert
- Abo-Stufen und Prime kommen aus Twitchs Chat-Benachrichtigungen. Nach dem Update einmal neu anmelden.

#### Sicherheit
- Die Medienauswahl der Einstellungsseite nimmt nur bekannte Dateien an.

## [0.2.1] - 2026-10-25

### English

#### Changed
- The settings page has tabs for each overlay and a compact header with the Twitch login.

#### Fixed
- The browser is opened through Windows itself instead of `rundll32`, which some virus scanners reported.

### Deutsch

#### Geändert
- Die Einstellungsseite hat Tabs für jedes Overlay und einen kompakten Kopf mit dem Twitch-Login.

#### Behoben
- Der Browser wird über Windows selbst geöffnet statt über `rundll32`, was einige Virenscanner gemeldet hatten.

## [0.2.0] - 2026-10-25

### English

#### Added
- Alert box for follows with image, text, sound and test alerts.
- Included images and sounds, plus uploads of your own files on the settings page.

### Deutsch

#### Neu
- Alertbox für Follows mit Bild, Text, Sound und Test-Alerts.
- Mitgelieferte Bilder und Sounds sowie Uploads eigener Dateien auf der Einstellungsseite.

## [0.1.0] - 2026-10-25

### English

#### Added
- Chat box for OBS that reads the Twitch chat anonymously, with Twitch, 7TV, BetterTTV and FrankerFaceZ emotes, Twitch name colors, announcements and removal of deleted messages.
- Companion app with tray icon that serves the overlays and a local settings page with live preview.
- Twitch login with a device code for all badges and the streamer icons in a shared chat.
- Release archives for Windows, Linux and macOS.

### Deutsch

#### Neu
- Chatbox für OBS, die den Twitch-Chat anonym liest, mit Emotes von Twitch, 7TV, BetterTTV und FrankerFaceZ, Twitch-Namensfarben, Ankündigungen und dem Entfernen gelöschter Nachrichten.
- Begleit-Anwendung mit Tray-Icon, die die Overlays und eine lokale Einstellungsseite mit Live-Vorschau ausliefert.
- Twitch-Login per Gerätecode für alle Badges und die Streamer-Icons im geteilten Chat.
- Release-Archive für Windows, Linux und macOS.
