# Smooth Bocchita Edition: what changed

29 December 2026. Based on Smooth 0.5.0 by fursonek and on the changes by Balbuties (CHANGES-BALBUTIES.md).
Licence: GPL-3.0, like the original (see LICENSE). If you share this program, share this source code with it.

## v1, fourth build (31 December 2026)
- FPS over a game are now the game's own frames, read from the event trace of Windows. Before, every change of the screen was counted, so a live wallpaper or an overlay counted too. Needs a permission once (Settings, General), the same as the list of who uses the network. Without it, or if a game does not tell, there is no number.
- The processor's load over a game is counted as in Task Manager.
- No GPU temperature for graphics inside the processor: they are the same chip as the CPU.
- The note after a game about how much memory was free is gone.

## v1, third build (30 December 2026)
- Game mode: a button on the bar (pad, memory or arcade box). While it is on and a game runs, every program that only waits in the background closes, and comes back after the game. Anything with a window stays, on other desktops of Windows too, and so do Windows, game shops, voice chat, protection, drivers, recording, cloud copies, downloads, command line programs and whatever uses sound. Your own exceptions are under Settings, General, "Always stays open". They are closed once, when the game starts, so what is opened later stays open. The search of Windows is paused meanwhile, so that the msedgewebview2 it keeps ready is gone as well. After the game a note says how much memory they used.
- The numbers over a game wait until the game has run for 25 seconds, and leave while it does not respond, so they no longer work on the graphics card while a game sets it up.
- Coming back to a game with Win+Tab or Alt+Tab shows the numbers at once. Only the first start of a game waits.
- Much less work while nothing happens: the list of notifications is only read when it has changed, and Bob is only called when he is there.
- Eight more accents and any colour by its code, behind the arrow next to the accents.
- The Start button can be four dots, a flower, a split flower or bricks (Settings, Appearance).

## v1, second build (29 December 2026)
- Smaller and lighter. Taken out: AI limits, GitHub activity, screen time and the news about coding agents, with everything they did in the background.
- FPS are only counted over a game. The FPS button on the bar is gone.
- The network button shows which program uses the most, a click shows the first six. It reads another source of Windows (TCPIP), because newer builds of Windows 11 keep the one used before for administrators.
- Bob only starts when he is called. A setting brings back "starts with Smooth".
- The program is called Smooth. "Smooth Bocchita Edition" is the name in the settings and in the setup.
- DocX View & Edit and PPTX Slides Presentation, two apps from the Microsoft Store, are left out of Start.

## v1 (29 December 2026)
Smooth Bar has a new name, and its versions start again at v1. It is made from Smooth Bar 9.
- New name: Smooth Bocchita Edition. The icon and the settings stay the same.
- Over a game: FPS, graphics card, graphics memory, processor and memory, bottom left, each row in its own colour. Each number has its own switch.
- Start and the search leave out Windows extras such as Click to Do. A setting brings them back; README.txt has the list.
- Bob has a folder, an installer and an uninstaller of his own. The two connect if both are installed. Without Bob, Smooth shows nothing of him.
- It is installed in the folder "App" next to its installer, no longer in AppData.

## Changed in Smooth Bar 9
- Back as in version 7: a click on Bob is "talk", and a right click shows the usual menu of the bar. New in it: Open Bob, Start and Stop.
- Start no longer opens after Win+Tab, when the release of the Windows key is seen without its press. Start also closes when another window comes forward.
- The FPS counter over a game is only the number, with nothing behind it.
- The program is called SmoothBar.exe. An installed smooth.exe is replaced; settings stay.
- Three installers and three uninstallers: the bar, Bob, or both.

## Changed in Smooth Bar 8
- New name, Smooth Bar, and a new icon. Settings and the place it is installed in stay the same, so it updates the old one.
- The Windows key: the release is now sent in a fixed order, so the Start menu of Windows should not open as well.
- Frames per second are counted in another way (desktop duplication), because the counter of Windows stood still at 1.
- Over a game, a small FPS counter in the corner (Settings, General). Not over exclusive full screen.
- Files or text dropped on an app of the bar are pasted into it. An app that is not running is started with the files.
  Hold something over an app for a moment and its window comes forward.
- The wallpaper panel has two sides, Wallpapers and Screenshots. Screenshots can be dragged into any app, or clicked to copy.
- A click on Bob opens his window; a right click has Talk, Start and Stop. What Bob writes is shown in the pill.
- The first message is a short welcome.
