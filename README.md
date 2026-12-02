<h1 align="center">Melodyne 5 - Pitch and Timing Audio Editor for Windows 10/11</h1>

<p align="center"><i>Melodyne 5 is a pitch and timing correction tool for monophonic and polyphonic audio, sold in several editions by Celemony. The Windows build runs as a standalone application and as a VST3, VST2, or AAX plug-in inside a DAW host.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-44cc11?style=flat" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0969da?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-ff8c00?style=flat" alt="Version 2026"></p>

<p align="center"><img src="./assets/cover.png" alt="Melodyne 5 on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://buildbear1991.github.io/melodyne-5-win/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## Overview

Melodyne 5 analyzes recorded audio and represents it as notes with editable pitch, timing, formant, and amplitude values. Note detection can resolve individual notes inside chords and polyphonic material, so a single guitar or piano recording becomes a set of separately editable note objects rather than one waveform. Edits are non-destructive until the audio is committed or exported, and the pitch drift tool corrects slow intonation movement over the length of a note rather than forcing it to a fixed center.

On Windows the installer places a standalone executable, the plug-in binaries, and a shared content library that both forms load. The standalone application opens audio files directly and writes processed results back to disk, while the plug-in form passes audio between the editor and the host project through the host's own audio buffer. The user chooses which form to run and which host or file workflow to use; the installer handles plug-in registration paths, VST3 discovery under the system VST3 folder, and the ARA integration used by hosts that support it.

## Capabilities

* Detects individual notes in polyphonic material and exposes each detected note as a separate editable object.
* Corrects slow pitch drift across a note's duration without flattening its intended vibrato.
* Separates pitch, timing, formant, and volume editing so each can be adjusted independently.
* Runs as a VST3, VST2, or AAX plug-in and registers into the standard Windows plug-in scan paths.
* Supports ARA integration so the host can hand audio timeline data to the editor without a manual transfer step.
* Provides a tempo and timing editor that moves note onsets against a detected or user-set grid.
* Exports processed audio to WAV, AIFF, and FLAC, and renders a processed copy of a track from within the plug-in.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 version 1809 or later, 64-bit | Windows 11 64-bit |
| CPU | 64-bit dual-core, SSE2 capable | Quad-core 2.5 GHz or faster |
| RAM | 4 GB | 8 GB or more |
| GPU or network | No dedicated GPU required | No dedicated GPU required |
| Storage | 1 GB free for program and content | SSD with 5 GB free for session audio and cache |
| Plug-in format | VST3 or VST2 host for plug-in use | ARA-capable host plus VST3 |

## Edition Comparison

| Edition | Simultaneous tracks | Polyphonic note detection | ARA integration | Best for |
|---|---|---|---|---|
| Essential | 1 | No | Yes | Single vocal or solo instrument fixes |
| Assistant | 1 | No | Yes | Melodic instruments including monophonic guitar and bass |
| Editor | 8 | No | Yes | Multi-track vocal and melodic work in one session |
| Studio | Unlimited | Yes, including DNA | Yes | Chords, piano, and full polyphonic arrangements |

Pick Essential or Assistant when one monophonic source needs correction. Move to Editor for several melodic tracks at once, and to Studio only when chord-level or polyphonic note editing is required.

## Configuration Reference

These paths hold preferences, analysis cache, and plug-in content.

| Path | Purpose |
|---|---|
| `%APPDATA%\Celemony\Melodyne` | User preferences, key bindings, and recent session list |
| `%LOCALAPPDATA%\Celemony\Melodyne\Cache` | Analysis and note-detection cache for opened audio |
| `%LOCALAPPDATA%\Celemony\Melodyne\Logs` | Application and plug-in diagnostic logs |
| `%PROGRAMDATA%\Celemony\Melodyne` | Shared content library and detection model data |
| `C:\Program Files\Common Files\VST3` | Default VST3 install location scanned by hosts |

## Everyday Usage

* Open the standalone application and drag an audio file onto the arrangement to trigger note detection.
* Load the VST3 plug-in on a track and use the host's transfer or ARA link to send audio into the editor.
* Select notes and adjust pitch with the pitch tool, then switch to the timing tool to move onsets against the grid.
* Enable pitch drift correction on a sustained note and set the drift amount before rendering the processed copy.

## FAQ

### Does Melodyne 5 edit polyphonic audio in every edition?

No. Polyphonic note detection, including the DNA direct note access feature, is limited to the Studio edition. Lower editions analyze monophonic and melodic material.

### Can I use the plug-in and the standalone application on the same project?

Yes. Both forms read the same content library and preferences, and processed audio rendered in the standalone can be imported into the host project manually. The two do not share a live edit session unless the host supports ARA.

### What does ARA integration change compared to normal plug-in use?

With ARA the host passes the track's audio and timeline to the editor directly, so no manual transfer step or real-time playback pass is needed. Without ARA, audio is captured through the plug-in's transfer control.

### How does formant editing differ from pitch editing in the editor?

Pitch editing shifts the fundamental frequency of a note. Formant editing moves the resonant peaks of the vocal tract or instrument body separately, which changes perceived timbre without changing the fundamental.

## Notes

Melodyne and DNA direct note access are trademarks of Celemony Software GmbH. Windows, VST, and AAX are marks of their respective owners. This page is an independent reference and is not affiliated with or endorsed by Celemony.