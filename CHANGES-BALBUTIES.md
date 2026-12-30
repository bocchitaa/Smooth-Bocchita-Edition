# Smooth, changed by Balbuties

Based on Smooth 0.5.0 (commit 54532c4) from https://github.com/fursonek/smooth, changed on 26 and 27 December 2026.
Licence: GPL-3.0, like the original (see LICENSE). If you share this program, share this source code with it.

## Changed

- Wi-Fi: networks that only take WPA3 get a WPA3 profile. Before, they always got a WPA2 one.
- Wi-Fi: new networks that need a user name, like eduroam, open the Windows Wi-Fi settings instead of asking only for a password.
- Clipboard history is off until you switch it on (Settings, Privacy).
- The saved clipboard list is encrypted by Windows for your account (stash.dat). An old readable stash.json is taken over
  and deleted. Copied pictures are still ordinary files.
- Looking for updates is off by default, and this copy never replaces itself with the original. It opens the release page instead.
- A "Show desktop" button for the bar (Settings, Bar): one click shows the desktop, another brings the windows back.
- The bar starts with internet traffic, memory, processor, status, pill, apps and "Show desktop". AI limits is off until you add it. An unchanged original bar becomes this one once.
- Dark theme and snappy movement from the start.
- A message from Balbuties when it starts for the first time.
- Windows 10: the memory and "Hide from the bar" icons, which its icon font lacks, are drawn with the closest ones it has. The idea is from uqruu8 (https://github.com/fursonek/smooth/pull/99).
- Three new islands (Settings, Bar): frames per second left of the internet traffic, an app of your choice left of that,
  and Bob, the voice assistant, between the apps and "Show desktop". An older bar gets them once.
- The frames are those Windows puts on the screen (counted by its compositor), not the frame rate inside a game.
- A "Quit Smooth" button in the corner of the settings window, on every page.
- Faster start: a taskbar left hidden by a switched off computer is no longer shown and hidden again first, and
  "Start with Windows" ends the wait Windows gives startup apps (Explorer\Serialize, for your account, all apps).
- Bob, the voice assistant, works together with Smooth (version 6): he starts and closes with it unless you switch that off,
  his button on the bar shows what he is doing, and Settings has a page for him. He stays a program of his own;
  the two talk over port 47622 of this computer only. His code is in the folder Bob of the package.
- The wallpaper panel can show a folder of your choice, the newest pictures first (version 7). Without one it leaves out screenshots.
- The taskbar guard, the second small process, can be switched off (Settings, General). It is on from the start.
- Built with the GNU toolchain (x86_64-pc-windows-gnu).
