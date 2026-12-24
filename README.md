# Rayhunter (Community Custom Build)
![Tests](https://github.com/EFForg/rayhunter/actions/workflows/main.yml/badge.svg)

![Rayhunter Logo - An Orca taking a bite out of a cellular signal bar](https://www.eff.org/files/styles/media_browser_preview/public/banner_library/rayhunter-banner.png)

> **Huge, heartfelt thanks to the [Electronic Frontier Foundation (EFF)](https://www.eff.org/)!**
>
> Rayhunter exists thanks to the tireless work, telecom research, and open-source stewardship of the EFF and the upstream [EFForg/rayhunter](https://github.com/EFForg/rayhunter) maintainers and contributors. Everything in this fork stands on the shoulders of their groundbreaking tool for protecting privacy and detecting cellular surveillance. If you find Rayhunter valuable, please consider **[donating to EFF](https://eff.org/donate-rayhunter)** and supporting the upstream project!

Rayhunter is a project for detecting IMSI catchers, also known as cell-site simulators or stingrays. It was first designed to run on a cheap mobile hotspot called the Orbic RC400L, but thanks to community efforts, it can [support some other devices as well](https://efforg.github.io/rayhunter/supported-devices.html).
It's designed to be as easy to install and use as possible, regardless of your level of technical skills, and to minimize false positives.

---

## GUI Overview & How to Use It

![Rayhunter Desktop GUI Installer and Web UI Overview](./doc/images/gui-overview.jpg)

Rayhunter includes **two graphical interfaces**:
1. **Desktop GUI Installer (`Rayhunter-Installer`)** — A guided desktop app (built with Tauri) that installs Rayhunter onto your mobile hotspot without touching a terminal.
2. **On-Device Web UI (`http://192.168.1.1:8080`)** — Served directly from your hotspot once installed, letting you monitor captures, inspect heuristic warnings, download/manage recordings, and configure settings from any browser or phone.

### Installing with the Desktop GUI (Windows)
1. Download `Rayhunter-Installer_0.13.0_x64-setup.exe` from the [Releases page](https://github.com/4o4R/rayhunter/releases) (or grab the CLI bundle `rayhunter-cli-v0.13.0-custom-windows-x86_64.zip` if you prefer the command line).
   * *TP-Link users:* insert a FAT-formatted SD card first to store recordings.
2. Run the setup `.exe`. Because the binary is not code-signed by Microsoft, Windows Defender SmartScreen may prompt you — click **More info → Run anyway**, complete the setup wizard, and leave **Run Rayhunter Installer** checked.
3. Follow the **4-step wizard** inside the Rayhunter Installer:
   * **Step 1 — Select Device:** Choose your hotspot (e.g., Orbic RC400L, TP-Link M7350/M7310/M7200, Moxee, T-Mobile TMOHS1, UZ801, Wingtech, or PinePhone).
   * **Step 2 — Configure:** Enter your device's admin password (and optional IP / data directory / config reset flags).
   * **Step 3 — Connect:** Follow the on-screen instructions to connect your computer to the hotspot's Wi-Fi network (for network-based installers).
   * **Step 4 — Install:** Click **Install** and watch the live progress log. The installer uploads the ARMv7 `rayhunter-daemon`, `rootshell`, and Wi-Fi tools, then reboots your device.
4. Once the hotspot reboots, reconnect to its Wi-Fi and open **`http://192.168.1.1:8080`** in your browser to use the Rayhunter Web UI!

### Using the Web UI
* **Live Status & Severity Badges:** See your active capture and history at a glance, with color-coded `H / M / L` severity pills (`Red` = High, `Orange` = Medium, `Yellow` = Low, `Green` = 0 warnings).
* **Bulk Recording Actions:** Use the quick-select presets (*All, None, With warnings, No warnings, Empty*) to **Download selected** as a zip, **Re-analyze selected**, or **Delete selected** in one go.
* **Names & Notes:** Expand any recording and click **Edit Name / Notes** to label captures (e.g., *"Downtown Commute"*) so you don't have to guess from timestamps.
* **Browser GPS Client:** When `GPS Mode` is set to *API endpoint* in **Config**, click **Share Browser GPS** to stream your browser/phone's Geolocation fixes directly to Rayhunter.
* **Configuration & Retention:** Click **Config** in the top bar to toggle heuristics, enable Dark Mode, configure automatic recording retention (*Max Finished Recordings* + *Preserve recordings with warnings*), or opt into the raw `/dev/diag` HTTP tap.

---

## What's Added & Changed in This Fork

Built on top of `EFForg/rayhunter` `v0.13.0`, this fork merges four high-value upstream PRs and adds several community-requested features and fixes:

### Merged Upstream Pull Requests
* **[EFForg/rayhunter#1205](https://github.com/EFForg/rayhunter/pull/1205)** — Bulk recording actions (checkboxes, quick filters, `/api/zip-recordings` bulk zip download, bulk delete) + fixes a race condition that could serve the wrong file if a recording was deleted mid-download.
* **[EFForg/rayhunter#1193](https://github.com/EFForg/rayhunter/pull/1193)** — Handles post-authentication IMEISV requests per 3GPP: downgrades integrity-protected & ciphered IMEISV requests to `Informational` to eliminate carrier false positives while keeping **High** alerts for unprotected requests.
* **[EFForg/rayhunter#1190](https://github.com/EFForg/rayhunter/pull/1190)** — Documentation for the GUI installer.
* **[EFForg/rayhunter#1182](https://github.com/EFForg/rayhunter/pull/1182)** — Promotes the no-NAS heuristic in the FAQ.

### New Features & Fixes
* **Severity breakdown badges (#363):** Collapsed recording rows now show `H / M / L` counts and color-code badges by highest severity.
* **Custom display names & notes (#501):** Add and edit human-readable names and notes on any recording (`POST /api/recording-metadata/{name}` + inline Web UI editor).
* **Bulk re-analysis (#300):** Re-run updated heuristics across multiple selected recordings directly from the Bulk Actions bar.
* **Automatic recording retention (#1202 / #1192 / #607):** Configure `max_recordings` and `keep_recordings_with_warnings` in Config to automatically prune the oldest finished captures while preserving recordings that triggered warnings.
* **Browser GPS client (#1047):** Built-in Web UI client using the browser Geolocation API to feed coordinates into `POST /api/gps`.
* **Opt-in raw `/dev/diag` HTTP tap (#984):** When `enable_diag_http_tap` is enabled in Config, streams raw HDLC diag bytes at `GET /api/diag-tap` (zero overhead when disabled or unused).
* **Clearer disk-full installer errors (#510):** Detects `No space left on device` and reports `df -h` output instead of failing with opaque checksum errors.
* **Automated RRC parser tests (#98):** Added unit tests in `telcom-parser/tests/rrc_parser_tests.rs`.
* **Docs improvements (#1129, #1017):** Corrected the Orbic RC400L supported bands table (removed erroneous 5G/Wi-Fi 6 entries) and added [Writing a Heuristic](./doc/writing-a-heuristic.md).

---

## Upstream EFF Resources

&rarr; Check out the official [installation guide](https://efforg.github.io/rayhunter/installation.html) to get started.

&rarr; To learn more about the aim of the project, and about IMSI catchers in general, please check out EFF's [introductory blog post](https://www.eff.org/deeplinks/2025/03/meet-rayhunter-new-open-source-tool-eff-detect-cellular-spying).

&rarr; For discussion, help, or to join the Mattermost channel and get involved with the project and community, check out the [many ways listed here](https://efforg.github.io/rayhunter/support-feedback-community.html)!

&rarr; To learn more about the project in general, check out the [Rayhunter Book](https://efforg.github.io/rayhunter/).

**LEGAL DISCLAIMER:** Use this program at your own risk. We believe running this program does not currently violate any laws or regulations in the United States. However, we are not responsible for civil or criminal liability resulting from the use of this software. If you are located outside of the US please consult with an attorney in your country to help you assess the legal risks of running this program.

*Good Hunting!*
