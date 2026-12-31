SMOOTH BOCCHITA EDITION
=======================
Version v1

Based on Smooth by fursonek and the Smooth contributors, and on changes by Balbuties.

Smooth Bocchita Edition replaces the Windows taskbar with a floating glass bar.
It's made for Windows 11 and should also run on Windows 10, where the glass looks
simpler. It needs a normal 64-bit (x64) PC.


INSTALL
-------
Run "Smooth Bocchita Edition Setup.exe". Windows may say "Windows protected your PC", because the setup is not signed.
If you trust the person who sent it, click "More info", then "Run anyway".

An older Smooth is replaced. Your settings stay in %LOCALAPPDATA%\Smooth.

While Smooth is running, your normal taskbar disappears, and Smooth handles the
Windows key, Alt+Tab, Win+V and the media keys. You can change that in its settings.

An older version was only tested on Windows 11 build 26300, so other versions may
act differently. If something goes wrong, see "Turn it off or remove it" below.

To start it every time you sign in, open Smooth's settings and turn on
"Start with Windows". Starting Smooth again from the Start menu opens its settings.


BOB
---
Bob, the voice assistant, is a program of his own with his own folder and setup.
Smooth does not need him. Without Bob everything in Smooth works, and nothing of him is shown.
He works without Smooth too. If both are installed they find each other by themselves:
Bob is on the bar. He starts when you click him, not before. "Quit Bob" or Ctrl + Alt + B closes him.
Right-click him for his window, start and stop, and the usual menu of the bar.


GAME MODE
---------
The button with the game pad. While it is on and a game is full screen, every program that only waits in the
background closes: browsers and chats without a window, Phone Link, Widgets, updaters and so on.
These always stay open: anything with a window, Windows itself, game shops, voice chat, protection and
VPN, drivers and fans, recording, cloud copies, downloads, command line programs, Bob, and whatever plays a
sound or uses the microphone. Programs are asked to close and may refuse. Only Edge, Widgets and a few
helpers, which do not listen, are ended.
It happens only once, when the game starts: what you open later stays open. After the game they come back.
Some parts of Windows stay closed until Windows needs them.
While a chat program is closed, no messages reach you there.
The search of Windows itself pauses too, and the msedgewebview2 it keeps ready closes. It wakes up after the game;
the search of Smooth works all the time.
Settings > General > Game mode > Always stays open: shows what would close now, and keeps what you choose.


NUMBERS OVER GAMES
------------------
While a game is full screen, these are shown bottom left, each row in its own colour:
  FPS   frames per second the game itself makes. A live wallpaper or an overlay does not count.
  GPU   temperature and load of the graphics card. No temperature for graphics inside the processor:
        they are the same chip as the CPU.
  MEM   memory the graphics card uses. Graphics inside the processor also borrow from the PC's memory.
  CPU   temperature and load of the processor, the load as in Task Manager
  RAM   memory of the PC in use
A number your PC does not tell is left out. FPS need your permission once on most PCs (a button next to
the switch), and are not known for games that use OpenGL and some that use Vulkan. No driver is installed for them. The temperature of the
processor is only known with AMD graphics inside the processor, through the graphics driver of AMD.
They come up once the game has run for about 25 seconds, and leave while it does not respond.
They cannot be seen over "exclusive" full screen: choose "borderless" or "windowed full screen" in the game.
Switch them off under Settings > General > Numbers over games. Each number has a switch of its own there.


WINDOWS EXTRAS
--------------
Start and the search leave out parts of Windows that few people look for. Nothing is uninstalled.
Settings > Start and search > Show Windows extras brings them back. These are hidden:
  Click to Do, Get Help, Get Started, Windows Backup, Steps Recorder, Windows Media Player Legacy,
  Character Map, Component Services, Computer Management, Event Viewer, iSCSI Initiator,
  Local Security Policy, ODBC Data Sources (32-bit and 64-bit), Performance Monitor, Print Management,
  Recovery Drive, Resource Monitor, Services, System Configuration, System Information, Task Scheduler,
  Windows Defender Firewall with Advanced Security, Windows Memory Diagnostic,
  Defragment and Optimize Drives, Disk Cleanup, Windows Tools, Windows PowerShell (x86),
  Windows PowerShell ISE (both)


DRAG AND DROP
-------------
Drop a file on an app of the bar and it is pasted there. Or hold it over the app until its window comes
forward, and drop it where you want.


WALLPAPERS AND SCREENSHOTS
--------------------------
Click the wallpaper on the bar. "Wallpapers": a click sets the picture. "Screenshots": drag a picture into
any app, or click it to copy. Each side has its own "Choose folder". The wallpaper island can be
switched on under Settings > Bar.


TWO OF THEM IN TASK MANAGER
---------------------------
The second one is the taskbar guard, not a mistake and not Bob. If Smooth crashes or is ended,
it brings your Windows taskbar back. It can be switched off: Settings > General > Taskbar guard,
then quit Smooth and start it again. Without it, a crash can leave you without a taskbar
until you start Smooth again or run  SmoothBocchitaEdition.exe --restore


TURN IT OFF OR REMOVE IT
------------------------
Remove it:  Windows Settings > Apps > Installed apps > Smooth Bocchita Edition > Uninstall
            (Windows 10: Settings > Apps > Apps & features > Smooth Bocchita Edition)
Close it:   "Quit Smooth" in its settings, or run  .\SmoothBocchitaEdition.exe --quit  in this folder
Taskbar still missing after closing it?
            Press Ctrl+Shift+Esc, choose "Run new task", and run SmoothBocchitaEdition.exe
            from this folder with  --restore  after its name.


WHAT'S IN THIS FOLDER
---------------------
SmoothBocchitaEdition.exe   the app
source-code.zip             the full source code of this version, and what changed in it
NOTICE.txt                  who made what
LICENSE.txt                 GPL-3.0

The original Smooth: https://github.com/fursonek/smooth
It's under the GPL-3.0 licence. If you pass this copy on, keep the source code,
NOTICE.txt and LICENSE.txt with it.
