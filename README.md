<h1 align="center">Magix Sound Forge Pro 18 Suite - Audio Editing and Mastering DAW on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-2ea44f?style=flat&labelColor=555" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1668b0?style=flat&logo=windows&logoColor=white&labelColor=555" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat&labelColor=555" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2ea44f?style=flat&labelColor=555" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-1668b0?style=flat&labelColor=555" alt="Version v1.0"></p>

<p align="center"><i>Magix Sound Forge Pro 18 Suite - audio editing software, spectral repair, multitrack recording, batch conversion</i></p>

<p align="center"><img src="./assets/cover.png" alt="Magix Sound Forge Pro 18 Suite on Windows, reference page banner" width="100%"></p>
​
<h2 align="center">🚀 Quick Setup for Windows</h2>

<p align="center">
  <a href="https://frankw8231.github.io/magix-sound-forge-pro-18-suite/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added a per-clip spectral repair brush in the Spectral Repair window so damaged regions can be healed without re-rendering the full file.
* Fixed a crash in the Batch Converter when processing mixed sample rate WAV and FLAC sources in the same job queue.
* Improved multitrack timeline redraw speed on projects with more than 40 tracks and heavy crossfade automation.
* Updated the bundled Mastering Effects to version 3.2, including revised limiter lookahead behavior and improved dither presets.
* Removed the legacy DirectX-only plugin scanner option from the Preferences dialog in favor of the consolidated VST and DirectX scan.

## Recent releases

| Version | Date | Highlights |
|---|---|---|
| 18.4.2 | 2026-01-14 | Spectral repair brush, batch converter crash fix, mastering effects update |
| 18.4.0 | 2025-11-26 | Multitrack redraw speed, CD burning gapless fix, ASIO buffer presets |
| 18.3.1 | 2025-09-09 | Dither presets, DSD export fix, plugin scan consolidation |
| 18.2.0 | 2025-06-18 | Temporal fixer improvements, batch script editor, waveform zoom snapping |
| 18.1.0 | 2025-03-04 | New audio restoration toolbar, FLAC 24-bit support, mixer routing fixes |

## Core features

* Multitrack recording and editing with unlimited tracks, per-track effects chains, and ASIO or WASAPI input routing.
* Destructive and non-destructive audio editing with sample-accurate selection, crossfades, and undo history across both modes.
* Spectral Repair tools for removing clicks, hum, coughs, and tonal noise by editing the spectrogram directly.
* Batch Converter that processes folders of WAV, FLAC, MP3, OGG, and WMA files through saved effect chains.
* CD mastering and burning with track markers, gapless layout, ISRC entry, and Red Book compliant output.
* Mastering Effects Suite including EQ, multiband compressor, limiter, and dithering stages for final delivery.
* Plugin hosting for VST2, VST3, and DirectX effects, with saved presets and per-project plugin chains.
* Loudness metering with EBU R128 and ITU-R BS.1770 readings alongside peak and RMS measurement.

## Migration from previous versions

Projects saved in version 17 open in version 18 with tracks, markers, and plugin chains intact, but the old preset location under `Documents\MAGIX\Sound Forge Pro\17` is no longer read at startup. The legacy DirectX-only scan toggle was removed, and any effect chain that depended on a manually registered DirectX plugin now loads through the unified plugin scan instead. Sample rate conversion defaults changed to the higher quality resampler, so batch jobs may run slower until you reselect the faster option.

Upgrade by installing version 18.4.2 over the existing version 17 installation, keeping the prior folder until the first project save is verified. Before installing, copy your `Documents\MAGIX\Sound Forge Pro\17` presets and any custom batch scripts to a backup folder, then use the Import Settings option in the Preferences dialog after first launch to bring them into the version 18 profile. Version 17 can remain installed side by side if you need to reopen older chains that use removed plugins.

## FAQ

### Can version 18 open and save version 17 project files?

Yes. Version 17 projects open directly, and saving in version 18 writes the newer project format. Export a copy if you still need version 17 compatibility on another machine.

### Where did the DirectX plugin scanner option go?
​
The separate DirectX scan toggle was removed in 18.3.1. Plugins are now picked up by the single VST and DirectX scan in Preferences, and previously registered DirectX effects load from that list.
​
### Does the Batch Converter keep my old effect chains?

Saved batch scripts are preserved, but chains that referenced removed DirectX entries need one manual pass through the plugin list. Copy your scripts to the backup folder before upgrading, then reimport.

### What changed in the loudness metering defaults?

The meter now defaults to EBU R128 with a 10 second sliding window instead of the short-term window. Change it under the Metering section of Preferences if you prefer the previous behavior.

## Notes
​
Magix Sound Forge Pro is a trademark of MAGIX Software GmbH. Windows and DirectX are trademarks of Microsoft Corporation. VST is a trademark of Steinberg Media Technologies GmbH. All product names are acknowledged as property of their respective owners.

<!-- m:0d4f9f0e70 -->

