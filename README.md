<h1 align="center">Reloop Djay Pro - Four-Deck DJ Mixing Suite for Windows 10/11</h1>
​
<p align="center"><img src="https://img.shields.io/badge/Status-Active-2b8a3e?style=flat" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1668b0?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2ea44f?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-2ea44f?style=flat" alt="Version 2026.1"></p>

<p align="center"><i>Reloop Djay Pro - stem separation, MIDI controller mapping, four-deck mixer, Windows DJ software</i></p>

<p align="center"><img src="./assets/cover.png" alt="Reloop Djay Pro on Windows, reference page banner" width="100%"></p>

<h2 align="center">Open the Setup Guide</h2>

<p align="center">
  <a href="https://nelsonraymond285.github.io/reloop-djay-pro/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added per-deck stem solo and mute toggles to the four-deck mixer, reachable from the mixer context menu and from mapped MIDI notes.
* Improved stem separation speed on CPU-only machines by roughly 30 percent through a revised model loader in the analysis queue.
* Fixed a bug where MIDI mapping profiles saved while a controller was unplugged were silently dropped on the next launch.
* Added FLAC and AIFF export options to the recording panel alongside the existing WAV and MP3 targets.
* Removed the legacy ASIO buffer slider from Preferences > Audio and replaced it with a single latency preset dropdown.

## Recent releases

| Version | Date | Highlights |
| --- | --- | --- |
| 2026.3 | 2026-03-11 | Stem solo and mute, faster separation, MIDI profile fix |
| 2026.2 | 2026-01-22 | FLAC export, latency presets, cue point snapping |
| 2026.1 | 2025-11-04 | Four-deck mixer rewrite, reactive waveform, controller detection |
| 2025.9.2 | 2025-09-16 | Playlist import fix, MIDI clock drift, hot cue rename |
| 2025.9.1 | 2025-07-29 | Stem separation beta, loop roll, library reindex speed |

## Core features

* Four independent decks with a shared crossfader and per-deck EQ, gain, and filter controls.
* Real-time stem separation that splits tracks into vocals, drums, bass, and other layers on import.
* MIDI controller mapping editor with learn mode, profile export, and per-deck conflict warnings.
* Library browser that indexes MP3, WAV, FLAC, AIFF, and M4A collections with BPM and key analysis.
* Recording panel with WAV, MP3, FLAC, and AIFF output for sets and individual stems.
* Cue point, loop, and loop roll tools with adjustable snap resolution down to 1/32 beat.
* Waveform display with reactive stem coloring and a zoomable overview strip across all four decks.

## Migration from previous versions

Version 2026.3 replaces the per-deck stem routing that shipped in 2025.9 with the new solo and mute model, so any saved stem automation in your existing sessions will load with all layers audible rather than muted. MIDI mapping profiles moved from the application folder to `%APPDATA%\Reloop\DjayPro\Mappings`, and audio device preferences are now stored per controller profile instead of per output device.

Before upgrading, open Preferences > MIDI and export each mapping profile to a `.rdjmap` file, and copy the contents of `%APPDATA%\Reloop\DjayPro\Mappings` to a backup folder. After installing 2026.3, use Preferences > MIDI > Import Profile to load the exported files back in, then re-select your audio device once in Preferences > Audio so the latency preset is written to the new location.
​
## FAQ

### Why does my controller show up in the device list but not respond to faders?

Open Preferences > MIDI, select the controller entry, and check that the mapping profile is set to an active profile rather than the empty default. If the profile is active, run Learn Mode on one fader to confirm the incoming MIDI channel matches the profile.

### Can I separate stems on a track that is already playing?
​
Yes. Drag the track onto a deck and choose Analyze Stems from the deck context menu. The mixer continues playing the original audio while the separated layers are written to a temporary cache, then switches to the stem playback engine when analysis finishes.

### Where does the stem cache live and can I clear it?

Stem caches are written to `%LOCALAPPDATA%\Reloop\DjayPro\Stems`. You can clear the folder from Preferences > Storage > Clear Stem Cache, which removes cached layers for tracks you have not played in the last 90 days, or delete the folder manually.

### What happens to my recordings when I change the export format?
​
Switching the format in the recording panel only affects new recordings. Existing files keep their original format, and the recording history shows the format next to each entry so you can tell WAV files from FLAC files at a glance.

## Notes

Reloop and Djay Pro are trademarks of their respective owners. This download ships the Windows desktop build of the Reloop DJ performance suite and is not affiliated with or endorsed by the hardware manufacturer or the original software vendor.

<!-- m:8a02c5839a -->
