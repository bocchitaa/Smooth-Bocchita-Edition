<h1 align="center">Smooth Bocchita Edition</h1>
<p align="center">A floating glass bar that takes the place of the Windows taskbar</p>

<p align="center"><b><a href="https://github.com/bocchitaa/Smooth-Bocchita-Edition/releases/download/bocchita-v1.1/Smooth.Bocchita.Edition.Setup.exe">Download the setup</a></b> · <a href="https://github.com/bocchitaa/Smooth-Bocchita-Edition/releases/tag/bocchita-v1.1">Release</a> · <a href="https://github.com/bocchitaa/Smooth-Bocchita-Edition/releases/download/bocchita-v1/Smooth.demo.mp4">Watch the video</a> · <a href="CHANGES-BOCCHITA.md">What changed</a></p>

https://github.com/user-attachments/assets/07a27993-7c2f-4e13-b523-85a0049a5e70

> **This is not the original.** Smooth was made by [fursonek](https://github.com/fursonek/smooth) and its contributors. Balbuties changed it into the
> [Balbuties Edition](https://github.com/balbuties/smooth-balbuties-edition), and this edition by [bocchitaa](https://github.com/bocchitaa) is built on that one.
> It is a separate version: install one edition at a time.

## What is different here

- **Game mode.** One click, and background programs close while you play.
- **Numbers over your game:** FPS, graphics card, processor and memory.
- **One button for wallpapers and screenshots,** with screenshots you can drag into any app.We all hate pressing the add files icon ik. lets not pretend.
- **The app that uses your internet the most** is shown right on the bar.
- **Bigger pool of colours and your Start button.**
- **Smaller and calmer.** AI limits, GitHub activity and screen time are taken out.
- **A normal setup** that installs, updates and keeps your settings.
- **Works with Bob,** a voice assistant, if you want him.

Each of these is explained below.

## Game mode

![The settings open over a game, with the numbers in the corner](docs/images/bocchita-game-mode.jpg)

Click the game pad on the bar before you play. When a full-screen game starts, every program that only waits in the background closes. After the
game they come back.

| | |
|---|---|
| **Closes** | programs without an open window: browsers and chats that hide in the background, Phone Link, Widgets, updaters |
| **Always stays** | anything with a window, Windows itself, game launchers, voice chat, antivirus and VPN, drivers and fan control, recording, cloud copies, downloads, command line programs, and whatever plays a sound or uses the microphone |
| **You decide** | *Settings → General → Game mode → Always stays open* shows what would close right now. Click *Keep open* next to anything you want to keep |

- Programs are asked to close and may refuse. Only Edge, Widgets and a few helpers that do not listen are ended.
- It happens once, when the game starts. What you open later stays open.
- `msedgewebview2`, which the search of Windows keeps ready, is gone too. For that, the search of Windows is paused until the game ends. The search of Smooth keeps working.
- While a chat program is closed, its messages do not reach you.
- If Smooth is cut off in the middle of a game, its next start brings everything back.
- What it gives is memory and quiet. How many more FPS that brings has not been measured, so nothing is promised.
- It stays on until you click it off.
- The button can be a game pad, a memory stick or an arcade box.

## Numbers over your game

![FPS, graphics card, memory and processor in the corner of a game](docs/images/bocchita-numbers.jpg)

Game mode and the numbers are two separate things. Use one, both or neither.

| | |
|---|---|
| FPS | the frames the game itself makes. A live wallpaper, an overlay or a video does not count |
| GPU | temperature and load of the graphics card. No temperature for graphics inside the processor, because they are the same chip |
| MEM | memory the graphics card uses |
| CPU | temperature and load of the processor, the load as in Task Manager |
| RAM | memory of the PC in use |

- Every number has its own switch under *Settings → General → Numbers over games*.
- **FPS need your permission once** on most PCs: click *Allow* below the FPS switch, then sign out of Windows and in again. It adds your account to the Windows group "Performance Log Users", which may read the log where Windows notes each frame.
- Nothing is put into the game. The numbers are a small window on top of it, and clicks go through them.
- They come up when the game has run for about 30 seconds, and at once when you switch back to it.
- They cannot be seen over "exclusive" full screen. Choose *borderless* in the game.
- What your PC does not tell is left out. The processor's temperature is only known with AMD graphics inside the processor.

> **The first version (before 31 December 2026) showed a wrong FPS number.** It counted every change of the whole screen, so with a live wallpaper a game at
> 45 could show 60. This is fixed in v1.1. If you have the first version, run the new setup over it: your settings stay.

## Wallpapers and screenshots in one button

![A screenshot is dragged from the panel into a chat](docs/images/bocchita-screenshots.jpg)

The button shows your current wallpaper. Click it to choose another one, or to see your latest screenshots. Drag a screenshot straight into a chat, or
click it to copy it. Turn the button on under *Settings → Bar → Wallpaper*.

You can also drop a file on any app of the bar to paste it there.

## Who uses your internet

![The network panel lists the apps that use the most](docs/images/bocchita-network.jpg)

The bar names the app that uses your connection the most. A click shows the first six with their speeds. No administrator rights are needed.

## Your colours, your Start button

![The bar in another colour with another Start button](docs/images/bocchita-colours.jpg)

Colours follow your wallpaper, or you choose one of 16, or type any colour code. The Start button can be four dots, a flower, a split flower or bricks.

## Everything else Smooth can do

This comes from the original by fursonek and from the Balbuties Edition:

- **The pill** in the middle shows what matters now: music, a timer, the next event, notifications, the volume, a login code to copy. Click it for the home panel with player, to-do list and calendar.
- **Start and search** with the Windows key: apps, games, settings, files, sums and the web. Windows extras that few people look for are left out, and a setting brings them back.
- **What you copied** with <kbd>Win</kbd>+<kbd>V</kbd>: texts, links, colours, files and pictures. Off until you switch it on, and the list is encrypted.
- **Alt+Tab** with live windows, and **quick settings** for Wi-Fi, Bluetooth, sound for every app, brightness and more.
- **Move things where you want them:** drag islands and apps along the bar. There is a Show desktop button too.
- Dark and light theme, English and Polish, keyboard control everywhere.

| Keys | |
|---|---|
| <kbd>Win</kbd> | Start and search |
| <kbd>Win</kbd>+<kbd>1</kbd>…<kbd>9</kbd> | that app on the bar |
| <kbd>Win</kbd>+<kbd>A</kbd> | quick settings |
| <kbd>Win</kbd>+<kbd>V</kbd> | what you copied |
| <kbd>Alt</kbd>+<kbd>Tab</kbd> | windows |

Each of these can be handed back to Windows in the settings.

## Getting it

1. Download **Smooth Bocchita Edition Setup.exe** from the [release](https://github.com/bocchitaa/Smooth-Bocchita-Edition/releases/tag/bocchita-v1.1) and open it.
2. Windows may say "Windows protected your PC", because the file is not signed: **More info**, then **Run anyway**.
3. Your taskbar gives way to the bar. That is all.

It is made for Windows 11 (64-bit). It should also run on Windows 10, where the glass looks simpler, but that has not been tried.

An older Smooth, also the Balbuties Edition, is replaced and your settings stay. To update, run a newer setup. It does not look for updates by itself.

**To remove it:** *Windows Settings → Apps → Installed apps → Smooth Bocchita Edition → Uninstall*. Your Windows taskbar comes back.

To build it yourself, get [Rust](https://rustup.rs) and the Visual Studio C++ build tools, and run `cargo build --release`.

## Your taskbar always comes back

- What the taskbar was like is written down **before** it is hidden.
- A second, tiny process waits next to Smooth. If Smooth quits or crashes, it puts the Windows taskbar back. That is why you see two of them in Task Manager.
- No system file is touched, and nothing is injected into other programs.
- If all else fails: <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>Esc</kbd>, *Run new task*, and start `SmoothBocchitaEdition.exe --restore`.

## Privacy

There is no account and no telemetry, and it does not look for updates unless you switch that on. Only what you turn on yourself uses the internet: the
weather (your town, to [Open-Meteo](https://open-meteo.com)) and calendars (the addresses you add). What you copy stays on your computer.

## Bob, if you want him

[Bob](https://github.com/bocchitaa/The-Bob-project) is a voice assistant and a separate program. If both are installed, he gets a place on the bar.
Without him nothing is missing, and Smooth shows nothing of him.

## Known limits

- A game in exclusive full screen covers the numbers.
- Games that use OpenGL, and some that use Vulkan, show no FPS. There is no guess instead.
- The FPS number follows a change after one to two seconds.
- The FPS were checked with a test game locked at 30, 37, 45 and 60, on one PC with AMD graphics. NVIDIA and Intel graphics have not been tried.
- While a program that runs as administrator is in front, the Windows key and Alt+Tab behave as usual there.
- It is young, so expect rough edges.

## Licence

A modified version, changes © 2026 bocchita, based on Smooth 0.5.0 by fursonek and the Smooth contributors, and on the changes by Balbuties. See
[NOTICE.txt](NOTICE.txt), [CHANGES-BOCCHITA.md](CHANGES-BOCCHITA.md) and [CHANGES-BALBUTIES.md](CHANGES-BALBUTIES.md).

The program is free software under the [GNU GPL, version 3](LICENSE). `motion`, `shapes` and `compose` can be used in anything, under MIT or Apache 2.0.
Weather data by [Open-Meteo](https://open-meteo.com), CC BY 4.0. The mountain in the pictures: Mount Fuji by Marion & Christoph Aistleitner, CC0, Wikimedia Commons.

Smooth is an independent project, not affiliated with or endorsed by Microsoft. Windows is a trademark of Microsoft.
