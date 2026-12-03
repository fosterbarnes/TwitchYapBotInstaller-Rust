# TwitchYapBotInstaller-Rust
This bot reads everything in your twitch chat and learns how to speak. Just type "!yap" in chat. This is a Windows only application.

<p align="center">
  <img src="https://github.com/user-attachments/assets/0e3da20f-a635-4749-a04a-83609ac17a40" alt="yap example">
</p>

 **Operates locally without communicating and/or operating with AI or large language models (LLMs).**

## How to use it
1. Download & install both x86 & x64 versions of [Microsoft Visual C++ Redistributable](https://learn.microsoft.com/en-us/cpp/windows/latest-supported-vc-redist?view=msvc-170) from the buttons below:

<p align="center">
  <a href="https://aka.ms/vs/17/release/vc_redist.x86.exe"><img src="https://raw.githubusercontent.com/fosterbarnes/res/main/btn/x86Installer.svg" width="210" alt="vc_redist.x86.exe"></a>
  &nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;
  <a href="https://aka.ms/vs/17/release/vc_redist.x64.exe"><img src="https://raw.githubusercontent.com/fosterbarnes/res/main/btn/x64Installer.svg" width="210" alt="vc_redist.x64.exe"></a>
</p>

2.  Download & install the latest release of `Yap.Bot.Installer.exe` from the button below:

<p align="center">
  <a href="https://github.com/fosterbarnes/TwitchYapBotInstaller-Rust/releases/download/v5.1.2/Yap.Bot.Installer.v5.1.2.exe">
    <img src="https://raw.githubusercontent.com/fosterbarnes/res/main/btn/download.svg" width="210" alt="Download Yap Bot Installer v5.1.2">
  </a>
</p>

3. Log in to an existing second twitch account in your default browser or make a new twitch account if you haven't already.  
*(This account is what the bot uses to message in chat. Giving the app authentication to your main twitch account is not required or recommended)*

4. Follow the in-app setup to get your account connected and configure the options to your liking.

After setup is done, run the shortcut from your desktop or start menu app list before you start stream. Happy yappin'

The install will live at `YourUserName\AppData\Roaming\YapBot`. User specified install locations are planned for the future

When a new update is pushed, you'll be notified unobtrusively on app launch and have the option to easily update to the latest version. No need to come back to this repo and download anything after the initial installation.

## How it works
- Train Yap Bot by just typing in chat. All chatters' messages will be added to the database
- This app runs locally without communicating with AI models or large language models (LLMs)
- When Yap Bot is run, it'll use previous chat messages to formulate a new, randomized message
- In addition to being able to run the bot with "!yap", you can also give it a starting point for the sentence it generates. e.g. "!yap dingus"
- These messages can only start with a word that has previously started a chat message, so don't expect every word to work unless it has been indexed
- You can "train" the bot by feeding it chat messages with a starting word you'd like to add to the database. e.g. "dingus poop fart butt"


## How it's made
- The core script is built on [TwitchMarkovChain](https://github.com/fosterbarnes/TwitchMarkovChain) in python. Many, many details and "hidden" options are listed on this repo
- The installer, client app, updater & tray app are built using [Rust](https://www.rust-lang.org)

## Components
- `Yap Bot Installer v5.1.2.exe` is responsible for making sure python and necessary dependencies are installed to `User\AppData\Roaming\YapBot`
    - Included binaries: `TwitchYapBot.exe`, `YapBotUpdater.exe` & `YapBotTray.exe`
	- Included files & folders: `TwitchMarkovChain` & `yap_icon_purple.ico`
- `TwitchYapBot.exe` is responsible for running the python chat bot, (`TwitchMarkovChain.py`) showing its output, shutting it down, restarting it, and editing its settings. In Yap Bot's previous rendition, these settings had to be changed manually in a .json file
- `YapBotUpdater.exe` is responsible for automatically updating `TwitchYapBot.exe` to the newest version
- `YapBotTray.exe` is a standalone binary that runs Yap Bot in the Windows system tray. We switch between `TwitchYapBot.exe` & `YapBotTray.exe` based on the user's settings, or when they press the "to tray" button in the GUI

## Screenshots
Yap Bot Installer:

<img width="800" height="610" alt="Yap Bot Installer" src="https://github.com/user-attachments/assets/835e3973-5907-44b6-9071-61347f4ea31d" />



TwitchYapBot:

<img width="800" height="547" alt="TwitchYapBot" src="https://i.postimg.cc/rwBZRmTR/Twitch-Yap-Bot-M9big5-ETun.png" />



YapBotUpdater:

<img width="400" height="112" alt="YapBotUpdater" src="https://github.com/user-attachments/assets/2fef4e40-87e0-4f51-be38-ac98bd5dcf58" />




YapBotTray:

<img width="302" height="213" alt="YapBotTray" src="https://i.postimg.cc/9QNJ2mzd/JGj-Z4ccaf6.png" />


## Notes about v5.0.3 and v5.0.4
1. If you encounter this error when launching Yap Bot:
   
  ![errorScreenshot](https://i.postimg.cc/NMtTnkmt/Virtual-Box-VM-f5dcj-WRF3-O.png)

- Download and install [vc_redist.x86.exe](https://aka.ms/vs/17/release/vc_redist.x86.exe) then restart the app

2. Starting in v5.0.3, Windows may incorrectly flag the installer as a virus. You may need to allow your browser to download it. If Windows blocks it from running, click the Windows Security notification that pops up, then allow it to run. More info on setting exclusions in Windows Security if needed: https://www.elevenforum.com/t/add-or-remove-exclusions-for-microsoft-defender-antivirus-in-windows-11.8797/

	This is a known problem with the app, but not much can be done about it. Fixing this false flag would mean paying hundreds of dollars a year for code-signing. The component that's most likely triggering antivirus is [traymond-tcp](https://github.com/fosterbarnes/traymond-tcp). Yap Bot is built on the [egui](https://github.com/emilk/egui) library, which does not have the ability to natively minimize windows to the system tray. To be able to add this feature, I had to fork the original build of [traymond](https://github.com/fcFn/traymond) and edit it to be able to communicate with Yap Bot. The original traymond waits for a set keyboard combination from the user, then minimizes the selected window to tray when those keys are pressed. Because of this keyboard monitoring, some antivirus programs interpret this as malicious and attempt to block it. In its current reworked state, we don't even use the key-combo function, and just use it to receive commands from Yap Bot, then minimize Yap Bot to tray, but this original code remains in the project.

	All of that being said, always exercise caution when running unknown apps from github. This app and traymond-tcp are completely open source, so feel free to go through the code and build for yourself if you're worried about anything malicious.
	
## Support

If you have any issues, create an issue from the [Issues](https://github.com/fosterbarnes/TwitchYapBotInstaller-Rust/issues) tab and I will get back to you as quickly as possible.

If you'd like to support me, follow me on twitch:
https://www.twitch.tv/fosterbarnes

or if you're feeling generous drop a donation:
https://coff.ee/fosterbarnes
