# SampleVault

**A desktop sample library manager for music producers.**

![SampleVault](assets/samplevault.png)

SampleVault helps you organize, browse, analyze, and preview your local audio sample collection. It automatically extracts musical metadata, making it easier to identify samples by tempo and key without opening them individually.

## Features

- **Audio library management** — Import folders and automatically scan supported audio files.
- **Metadata extraction** — Automatically detect BPM, musical key, duration, sample rate, and channel information.
- **Waveform visualization** — Generate and display audio waveforms for individual samples.
- **Audio playback** — Preview samples directly inside the application, with playback controls, volume adjustment, and seeking.
- **Search** — Quickly find samples by filename.
- **Sorting** — Organize samples by name, BPM, musical key, format, or duration.
- **Persistent library** — Store sample records and extracted metadata in a local SQLite database.
- **Folder management** — Browse imported folders, rescan their contents, or remove them from the library without deleting the original files.

## Supported Formats

- MP3
- WAV
- FLAC
- OGG
- AAC
- M4A

## Tech Stack

| Technology | Purpose |
|---|---|
| Rust | Core application logic |
| Dioxus 0.7 | Desktop UI |
| Tailwind CSS | Styling |
| SQLite / rusqlite | Persistent library storage |
| Symphonia | Audio metadata extraction |
| bpm-key | BPM and musical key analysis |
| Rodio | Audio playback |
| Walkdir | Recursive directory scanning |

## Getting Started

### Prerequisites

- [Rust](https://www.rust-lang.org/tools/install)
- [Dioxus CLI](https://dioxuslabs.com/learn/0.7/getting_started/)

Install the Dioxus CLI if you haven't already:

```bash
cargo install dioxus-cli
```

### Installation

Clone the repository:

```bash
git clone https://github.com/threeseventhree/SampleVault.git
cd SampleVault
```

Build and run the desktop application:

```bash
dx serve --platform desktop
```

To create a production build:

```bash
dx build --platform desktop
```

## Usage

1. Launch SampleVault.
2. Click **Import Folder** and select a directory containing your audio samples.
3. SampleVault recursively scans the selected directory and analyzes supported audio files.
4. Browse your samples and inspect their detected BPM, musical key, format, and duration.
5. Select a sample to preview it in the built-in audio player.
6. Use the search field and sortable columns to find specific samples.
7. Use the folder menu to rescan a directory or remove it from your library.

Removing a folder from SampleVault only removes its records from the library. Your original audio files remain untouched.

## Project Structure

```text
src/
├── components/       # UI components
│   ├── folder_tree/  # Folder navigation
│   ├── sample_item.rs
│   └── player_controls.rs
│
├── database/         # SQLite connection, schema and repository
│
├── models/           # Application data models
│
├── services/         # Audio processing and library operations
│   ├── audio_player.rs
│   ├── library.rs
│   ├── metadata.rs
│   ├── scanner.rs
│   └── waveform.rs
│
├── app.rs            # Main application layout and state
└── main.rs           # Application entry point

assets/               # Application assets and styles
Cargo.toml            # Dependencies and project configuration
```

## Development

Start the development server:

```bash
dx serve --platform desktop
```

Dioxus 0.7 supports automatic Tailwind CSS integration, so a separate Tailwind CLI process is not required for the default setup.

---

*SampleVault is a personal project built with Rust and Dioxus.*