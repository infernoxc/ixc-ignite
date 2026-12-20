# Debloat

Removes Store apps and disables services you do not need.

## Amazon Alexa

**What it does:** Removes this Store app. Voice assistant app.

**What it does not do:** Removes it for your Windows account only. Never touches the Store, drivers, security parts or frameworks.

**Undo:** Reinstall free from the Microsoft Store ('Removed by this app' list).

**Exact change:**

```
Remove-AppxPackage -Package <full name of *AmazonAlexa*>
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/debloat.rs#L190)

## Disney+

**What it does:** Removes this Store app. Streaming app placed by the PC maker.

**What it does not do:** Removes it for your Windows account only. Never touches the Store, drivers, security parts or frameworks.

**Undo:** Reinstall free from the Microsoft Store ('Removed by this app' list).

**Exact change:**

```
Remove-AppxPackage -Package <full name of *Disney*>
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/debloat.rs#L190)

## Facebook

**What it does:** Removes this Store app. Sponsored app.

**What it does not do:** Removes it for your Windows account only. Never touches the Store, drivers, security parts or frameworks.

**Undo:** Reinstall free from the Microsoft Store ('Removed by this app' list).

**Exact change:**

```
Remove-AppxPackage -Package <full name of *Facebook*>
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/debloat.rs#L190)

## Hulu

**What it does:** Removes this Store app. Streaming app.

**What it does not do:** Removes it for your Windows account only. Never touches the Store, drivers, security parts or frameworks.

**Undo:** Reinstall free from the Microsoft Store ('Removed by this app' list).

**Exact change:**

```
Remove-AppxPackage -Package <full name of *Hulu*>
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/debloat.rs#L190)

## Instagram

**What it does:** Removes this Store app. Sponsored app.

**What it does not do:** Removes it for your Windows account only. Never touches the Store, drivers, security parts or frameworks.

**Undo:** Reinstall free from the Microsoft Store ('Removed by this app' list).

**Exact change:**

```
Remove-AppxPackage -Package <full name of *Instagram*>
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/debloat.rs#L190)

## LinkedIn

**What it does:** Removes this Store app. Sponsored app.

**What it does not do:** Removes it for your Windows account only. Never touches the Store, drivers, security parts or frameworks.

**Undo:** Reinstall free from the Microsoft Store ('Removed by this app' list).

**Exact change:**

```
Remove-AppxPackage -Package <full name of *LinkedIn*>
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/debloat.rs#L190)

## Netflix

**What it does:** Removes this Store app. Streaming app. You can still watch in the browser.

**What it does not do:** Removes it for your Windows account only. Never touches the Store, drivers, security parts or frameworks.

**Undo:** Reinstall free from the Microsoft Store ('Removed by this app' list).

**Exact change:**

```
Remove-AppxPackage -Package <full name of *Netflix*>
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/debloat.rs#L190)

## Prime Video

**What it does:** Removes this Store app. Streaming app.

**What it does not do:** Removes it for your Windows account only. Never touches the Store, drivers, security parts or frameworks.

**Undo:** Reinstall free from the Microsoft Store ('Removed by this app' list).

**Exact change:**

```
Remove-AppxPackage -Package <full name of *PrimeVideo*>
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/debloat.rs#L190)

## Spotify (Store version)

**What it does:** Removes this Store app. Remove only if you use the Spotify desktop installer or the web player.

**What it does not do:** Removes it for your Windows account only. Never touches the Store, drivers, security parts or frameworks.

**Undo:** Reinstall free from the Microsoft Store ('Removed by this app' list).

**Exact change:**

```
Remove-AppxPackage -Package <full name of *SpotifyMusic*>
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/debloat.rs#L190)

## TikTok

**What it does:** Removes this Store app. Sponsored app.

**What it does not do:** Removes it for your Windows account only. Never touches the Store, drivers, security parts or frameworks.

**Undo:** Reinstall free from the Microsoft Store ('Removed by this app' list).

**Exact change:**

```
Remove-AppxPackage -Package <full name of *TikTok*>
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/debloat.rs#L190)

## Twitter / X

**What it does:** Removes this Store app. Sponsored app.

**What it does not do:** Removes it for your Windows account only. Never touches the Store, drivers, security parts or frameworks.

**Undo:** Reinstall free from the Microsoft Store ('Removed by this app' list).

**Exact change:**

```
Remove-AppxPackage -Package <full name of *Twitter*>
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/debloat.rs#L190)

## Clipchamp video editor

**What it does:** Removes this Store app. Online-first video editor.

**What it does not do:** Removes it for your Windows account only. Never touches the Store, drivers, security parts or frameworks.

**Undo:** Reinstall free from the Microsoft Store ('Removed by this app' list).

**Exact change:**

```
Remove-AppxPackage -Package <full name of Clipchamp.Clipchamp>
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/debloat.rs#L190)

## Microsoft Teams (personal, new)

**What it does:** Removes this Store app. Consumer Teams chat.

**What it does not do:** Removes it for your Windows account only. Never touches the Store, drivers, security parts or frameworks.

**Undo:** Reinstall free from the Microsoft Store ('Removed by this app' list).

**Exact change:**

```
Remove-AppxPackage -Package <full name of MSTeams>
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/debloat.rs#L190)

## 3D Builder

**What it does:** Removes this Store app. 3D modelling app.

**What it does not do:** Removes it for your Windows account only. Never touches the Store, drivers, security parts or frameworks.

**Undo:** Reinstall free from the Microsoft Store ('Removed by this app' list).

**Exact change:**

```
Remove-AppxPackage -Package <full name of Microsoft.3DBuilder>
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/debloat.rs#L190)

## Cortana

**What it does:** Removes this Store app. Retired assistant.

**What it does not do:** Removes it for your Windows account only. Never touches the Store, drivers, security parts or frameworks.

**Undo:** Reinstall free from the Microsoft Store ('Removed by this app' list).

**Exact change:**

```
Remove-AppxPackage -Package <full name of Microsoft.549981C3F5F10>
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/debloat.rs#L190)

## Money

**What it does:** Removes this Store app. Finance news app.

**What it does not do:** Removes it for your Windows account only. Never touches the Store, drivers, security parts or frameworks.

**Undo:** Reinstall free from the Microsoft Store ('Removed by this app' list).

**Exact change:**

```
Remove-AppxPackage -Package <full name of Microsoft.BingFinance>
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/debloat.rs#L190)

## News

**What it does:** Removes this Store app. Headlines app. Nothing else depends on it.

**What it does not do:** Removes it for your Windows account only. Never touches the Store, drivers, security parts or frameworks.

**Undo:** Reinstall free from the Microsoft Store ('Removed by this app' list).

**Exact change:**

```
Remove-AppxPackage -Package <full name of Microsoft.BingNews>
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/debloat.rs#L190)

## Bing search app

**What it does:** Removes this Store app. Web search shortcut.

**What it does not do:** Removes it for your Windows account only. Never touches the Store, drivers, security parts or frameworks.

**Undo:** Reinstall free from the Microsoft Store ('Removed by this app' list).

**Exact change:**

```
Remove-AppxPackage -Package <full name of Microsoft.BingSearch>
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/debloat.rs#L190)

## Sports

**What it does:** Removes this Store app. Sports news app.

**What it does not do:** Removes it for your Windows account only. Never touches the Store, drivers, security parts or frameworks.

**Undo:** Reinstall free from the Microsoft Store ('Removed by this app' list).

**Exact change:**

```
Remove-AppxPackage -Package <full name of Microsoft.BingSports>
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/debloat.rs#L190)

## Weather

**What it does:** Removes this Store app. Weather app. The taskbar weather is separate.

**What it does not do:** Removes it for your Windows account only. Never touches the Store, drivers, security parts or frameworks.

**Undo:** Reinstall free from the Microsoft Store ('Removed by this app' list).

**Exact change:**

```
Remove-AppxPackage -Package <full name of Microsoft.BingWeather>
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/debloat.rs#L190)

## Copilot app

**What it does:** Removes this Store app. The Copilot assistant app.

**What it does not do:** Removes it for your Windows account only. Never touches the Store, drivers, security parts or frameworks.

**Undo:** Reinstall free from the Microsoft Store ('Removed by this app' list).

**Exact change:**

```
Remove-AppxPackage -Package <full name of Microsoft.Copilot>
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/debloat.rs#L190)

## Xbox app

**What it does:** Removes this Store app. Needed for Game Pass and Microsoft Store games. Keep it if you use either.

**What it does not do:** Removes it for your Windows account only. Never touches the Store, drivers, security parts or frameworks. Read the note first: you may still need it.

**Undo:** Reinstall free from the Microsoft Store ('Removed by this app' list).

**Exact change:**

```
Remove-AppxPackage -Package <full name of Microsoft.GamingApp>
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/debloat.rs#L190)

## Get Help

**What it does:** Removes this Store app. Support chat shortcut.

**What it does not do:** Removes it for your Windows account only. Never touches the Store, drivers, security parts or frameworks.

**Undo:** Reinstall free from the Microsoft Store ('Removed by this app' list).

**Exact change:**

```
Remove-AppxPackage -Package <full name of Microsoft.GetHelp>
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/debloat.rs#L190)

## Tips

**What it does:** Removes this Store app. Pop-up tips.

**What it does not do:** Removes it for your Windows account only. Never touches the Store, drivers, security parts or frameworks.

**Undo:** Reinstall free from the Microsoft Store ('Removed by this app' list).

**Exact change:**

```
Remove-AppxPackage -Package <full name of Microsoft.Getstarted>
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/debloat.rs#L190)

## 3D Viewer

**What it does:** Removes this Store app. 3D model viewer.

**What it does not do:** Removes it for your Windows account only. Never touches the Store, drivers, security parts or frameworks.

**Undo:** Reinstall free from the Microsoft Store ('Removed by this app' list).

**Exact change:**

```
Remove-AppxPackage -Package <full name of Microsoft.Microsoft3DViewer>
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/debloat.rs#L190)

## Microsoft 365 (Office) hub

**What it does:** Removes this Store app. An ad for Microsoft 365. Installed Office apps are not affected.

**What it does not do:** Removes it for your Windows account only. Never touches the Store, drivers, security parts or frameworks.

**Undo:** Reinstall free from the Microsoft Store ('Removed by this app' list).

**Exact change:**

```
Remove-AppxPackage -Package <full name of Microsoft.MicrosoftOfficeHub>
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/debloat.rs#L190)

## Solitaire and casual games

**What it does:** Removes this Store app. Ad-supported card games.

**What it does not do:** Removes it for your Windows account only. Never touches the Store, drivers, security parts or frameworks.

**Undo:** Reinstall free from the Microsoft Store ('Removed by this app' list).

**Exact change:**

```
Remove-AppxPackage -Package <full name of Microsoft.MicrosoftSolitaireCollection>
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/debloat.rs#L190)

## Sticky Notes

**What it does:** Removes this Store app. Desktop notes.

**What it does not do:** Removes it for your Windows account only. Never touches the Store, drivers, security parts or frameworks.

**Undo:** Reinstall free from the Microsoft Store ('Removed by this app' list).

**Exact change:**

```
Remove-AppxPackage -Package <full name of Microsoft.MicrosoftStickyNotes>
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/debloat.rs#L190)

## Mixed Reality Portal

**What it does:** Removes this Store app. VR headset setup. Not for SteamVR.

**What it does not do:** Removes it for your Windows account only. Never touches the Store, drivers, security parts or frameworks.

**Undo:** Reinstall free from the Microsoft Store ('Removed by this app' list).

**Exact change:**

```
Remove-AppxPackage -Package <full name of Microsoft.MixedReality.Portal>
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/debloat.rs#L190)

## New Outlook

**What it does:** Removes this Store app. Mail app. Remove it if you use a browser or another mail program.

**What it does not do:** Removes it for your Windows account only. Never touches the Store, drivers, security parts or frameworks.

**Undo:** Reinstall free from the Microsoft Store ('Removed by this app' list).

**Exact change:**

```
Remove-AppxPackage -Package <full name of Microsoft.OutlookForWindows>
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/debloat.rs#L190)

## People

**What it does:** Removes this Store app. Contacts app.

**What it does not do:** Removes it for your Windows account only. Never touches the Store, drivers, security parts or frameworks.

**Undo:** Reinstall free from the Microsoft Store ('Removed by this app' list).

**Exact change:**

```
Remove-AppxPackage -Package <full name of Microsoft.People>
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/debloat.rs#L190)

## Power Automate

**What it does:** Removes this Store app. Automation tool most people never open.

**What it does not do:** Removes it for your Windows account only. Never touches the Store, drivers, security parts or frameworks.

**Undo:** Reinstall free from the Microsoft Store ('Removed by this app' list).

**Exact change:**

```
Remove-AppxPackage -Package <full name of Microsoft.PowerAutomateDesktop>
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/debloat.rs#L190)

## Print 3D

**What it does:** Removes this Store app. 3D printing app.

**What it does not do:** Removes it for your Windows account only. Never touches the Store, drivers, security parts or frameworks.

**Undo:** Reinstall free from the Microsoft Store ('Removed by this app' list).

**Exact change:**

```
Remove-AppxPackage -Package <full name of Microsoft.Print3D>
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/debloat.rs#L190)

## Skype

**What it does:** Removes this Store app. Retired chat app.

**What it does not do:** Removes it for your Windows account only. Never touches the Store, drivers, security parts or frameworks.

**Undo:** Reinstall free from the Microsoft Store ('Removed by this app' list).

**Exact change:**

```
Remove-AppxPackage -Package <full name of Microsoft.SkypeApp>
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/debloat.rs#L190)

## Microsoft To Do

**What it does:** Removes this Store app. Task list app.

**What it does not do:** Removes it for your Windows account only. Never touches the Store, drivers, security parts or frameworks.

**Undo:** Reinstall free from the Microsoft Store ('Removed by this app' list).

**Exact change:**

```
Remove-AppxPackage -Package <full name of Microsoft.Todos>
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/debloat.rs#L190)

## Copilot provider

**What it does:** Removes this Store app. Background part of Copilot.

**What it does not do:** Removes it for your Windows account only. Never touches the Store, drivers, security parts or frameworks.

**Undo:** Reinstall free from the Microsoft Store ('Removed by this app' list).

**Exact change:**

```
Remove-AppxPackage -Package <full name of Microsoft.Windows.Ai.Copilot.Provider>
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/debloat.rs#L190)

## Dev Home

**What it does:** Removes this Store app. Developer dashboard.

**What it does not do:** Removes it for your Windows account only. Never touches the Store, drivers, security parts or frameworks.

**Undo:** Reinstall free from the Microsoft Store ('Removed by this app' list).

**Exact change:**

```
Remove-AppxPackage -Package <full name of Microsoft.Windows.DevHome>
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/debloat.rs#L190)

## Feedback Hub

**What it does:** Removes this Store app. Sends feedback to Microsoft.

**What it does not do:** Removes it for your Windows account only. Never touches the Store, drivers, security parts or frameworks.

**Undo:** Reinstall free from the Microsoft Store ('Removed by this app' list).

**Exact change:**

```
Remove-AppxPackage -Package <full name of Microsoft.WindowsFeedbackHub>
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/debloat.rs#L190)

## Maps

**What it does:** Removes this Store app. Offline maps app.

**What it does not do:** Removes it for your Windows account only. Never touches the Store, drivers, security parts or frameworks.

**Undo:** Reinstall free from the Microsoft Store ('Removed by this app' list).

**Exact change:**

```
Remove-AppxPackage -Package <full name of Microsoft.WindowsMaps>
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/debloat.rs#L190)

## Xbox sign-in UI

**What it does:** Removes this Store app. Needed by some Store games to sign in.

**What it does not do:** Removes it for your Windows account only. Never touches the Store, drivers, security parts or frameworks. Read the note first: you may still need it.

**Undo:** Reinstall free from the Microsoft Store ('Removed by this app' list).

**Exact change:**

```
Remove-AppxPackage -Package <full name of Microsoft.Xbox.TCUI>
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/debloat.rs#L190)

## Xbox Console Companion

**What it does:** Removes this Store app. Old Xbox app.

**What it does not do:** Removes it for your Windows account only. Never touches the Store, drivers, security parts or frameworks. Read the note first: you may still need it.

**Undo:** Reinstall free from the Microsoft Store ('Removed by this app' list).

**Exact change:**

```
Remove-AppxPackage -Package <full name of Microsoft.XboxApp>
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/debloat.rs#L190)

## Xbox Game overlay

**What it does:** Removes this Store app. Part of Game Bar.

**What it does not do:** Removes it for your Windows account only. Never touches the Store, drivers, security parts or frameworks. Read the note first: you may still need it.

**Undo:** Reinstall free from the Microsoft Store ('Removed by this app' list).

**Exact change:**

```
Remove-AppxPackage -Package <full name of Microsoft.XboxGameOverlay>
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/debloat.rs#L190)

## Xbox Game Bar

**What it does:** Removes this Store app. Win+G overlay and capture. OBS does not need it.

**What it does not do:** Removes it for your Windows account only. Never touches the Store, drivers, security parts or frameworks. Read the note first: you may still need it.

**Undo:** Reinstall free from the Microsoft Store ('Removed by this app' list).

**Exact change:**

```
Remove-AppxPackage -Package <full name of Microsoft.XboxGamingOverlay>
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/debloat.rs#L190)

## Xbox speech overlay

**What it does:** Removes this Store app. Part of Game Bar.

**What it does not do:** Removes it for your Windows account only. Never touches the Store, drivers, security parts or frameworks. Read the note first: you may still need it.

**Undo:** Reinstall free from the Microsoft Store ('Removed by this app' list).

**Exact change:**

```
Remove-AppxPackage -Package <full name of Microsoft.XboxSpeechToTextOverlay>
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/debloat.rs#L190)

## Phone Link

**What it does:** Removes this Store app. Links an Android phone or iPhone. Keep it if you use it.

**What it does not do:** Removes it for your Windows account only. Never touches the Store, drivers, security parts or frameworks. Read the note first: you may still need it.

**Undo:** Reinstall free from the Microsoft Store ('Removed by this app' list).

**Exact change:**

```
Remove-AppxPackage -Package <full name of Microsoft.YourPhone>
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/debloat.rs#L190)

## Media Player

**What it does:** Removes this Store app. The built-in music and video player. Keep it if you use it.

**What it does not do:** Removes it for your Windows account only. Never touches the Store, drivers, security parts or frameworks. Read the note first: you may still need it.

**Undo:** Reinstall free from the Microsoft Store ('Removed by this app' list).

**Exact change:**

```
Remove-AppxPackage -Package <full name of Microsoft.ZuneMusic>
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/debloat.rs#L190)

## Movies and TV

**What it does:** Removes this Store app. Video store app. VLC and other players are not affected.

**What it does not do:** Removes it for your Windows account only. Never touches the Store, drivers, security parts or frameworks.

**Undo:** Reinstall free from the Microsoft Store ('Removed by this app' list).

**Exact change:**

```
Remove-AppxPackage -Package <full name of Microsoft.ZuneVideo>
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/debloat.rs#L190)

## Mail and Calendar (old)

**What it does:** Removes this Store app. Retired mail app.

**What it does not do:** Removes it for your Windows account only. Never touches the Store, drivers, security parts or frameworks.

**Undo:** Reinstall free from the Microsoft Store ('Removed by this app' list).

**Exact change:**

```
Remove-AppxPackage -Package <full name of Microsoft.windowscommunicationsapps>
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/debloat.rs#L190)

## Microsoft Family

**What it does:** Removes this Store app. Parental controls front end.

**What it does not do:** Removes it for your Windows account only. Never touches the Store, drivers, security parts or frameworks.

**Undo:** Reinstall free from the Microsoft Store ('Removed by this app' list).

**Exact change:**

```
Remove-AppxPackage -Package <full name of MicrosoftCorporationII.MicrosoftFamily>
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/debloat.rs#L190)

## Microsoft Teams (personal)

**What it does:** Removes this Store app. Consumer Teams chat.

**What it does not do:** Removes it for your Windows account only. Never touches the Store, drivers, security parts or frameworks.

**Undo:** Reinstall free from the Microsoft Store ('Removed by this app' list).

**Exact change:**

```
Remove-AppxPackage -Package <full name of MicrosoftTeams>
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/debloat.rs#L190)

## Widgets (Windows Web Experience Pack)

**What it does:** Removes this Store app. Powers the Widgets board and news feed. Removing it turns the Widgets button off.

**What it does not do:** Removes it for your Windows account only. Never touches the Store, drivers, security parts or frameworks. Read the note first: you may still need it.

**Undo:** Reinstall free from the Microsoft Store ('Removed by this app' list).

**Exact change:**

```
Remove-AppxPackage -Package <full name of MicrosoftWindows.Client.WebExperience>
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/debloat.rs#L190)

## Candy Crush and King games

**What it does:** Removes this Store app. Pre-installed sponsored games.

**What it does not do:** Removes it for your Windows account only. Never touches the Store, drivers, security parts or frameworks.

**Undo:** Reinstall free from the Microsoft Store ('Removed by this app' list).

**Exact change:**

```
Remove-AppxPackage -Package <full name of king.com.*>
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/debloat.rs#L190)

## Bluetooth Audio Gateway

**What it does:** Disables the service. Bluetooth headsets as speakerphones.

**What it does not do:** Does not delete the service or its files.

**Undo:** Switch it off: the previous start type is restored. Restart to be sure.

**Exact change:**

```
HKLM\SYSTEM\CurrentControlSet\Services\BTAGService
    Start = 4 (Disabled), then the service is stopped
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/debloat.rs#L332)

## Connected User Experiences and Telemetry

**What it does:** Disables the service. Collects usage data and sends it to Microsoft.

**What it does not do:** Does not delete the service or its files.

**Undo:** Switch it off: the previous start type is restored. Restart to be sure.

**Exact change:**

```
HKLM\SYSTEM\CurrentControlSet\Services\DiagTrack
    Start = 4 (Disabled), then the service is stopped
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/debloat.rs#L332)

## Function Discovery Resource Publication

**What it does:** Disables the service. Shows this PC to others on the network.

**What it does not do:** Does not delete the service or its files.

**Undo:** Switch it off: the previous start type is restored. Restart to be sure.

**Exact change:**

```
HKLM\SYSTEM\CurrentControlSet\Services\FDResPub
    Start = 4 (Disabled), then the service is stopped
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/debloat.rs#L332)

## Fax

**What it does:** Disables the service. Fax support. Almost nobody uses it.

**What it does not do:** Does not delete the service or its files.

**Undo:** Switch it off: the previous start type is restored. Restart to be sure.

**Exact change:**

```
HKLM\SYSTEM\CurrentControlSet\Services\Fax
    Start = 4 (Disabled), then the service is stopped
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/debloat.rs#L332)

## Downloaded Maps Manager

**What it does:** Disables the service. Offline maps updates.

**What it does not do:** Does not delete the service or its files.

**Undo:** Switch it off: the previous start type is restored. Restart to be sure.

**Exact change:**

```
HKLM\SYSTEM\CurrentControlSet\Services\MapsBroker
    Start = 4 (Disabled), then the service is stopped
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/debloat.rs#L332)

## Program Compatibility Assistant

**What it does:** Disables the service. Pops up compatibility prompts for old programs.

**What it does not do:** Does not delete the service or its files.

**Undo:** Switch it off: the previous start type is restored. Restart to be sure.

**Exact change:**

```
HKLM\SYSTEM\CurrentControlSet\Services\PcaSvc
    Start = 4 (Disabled), then the service is stopped
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/debloat.rs#L332)

## Phone Service

**What it does:** Disables the service. Phone Link calling.

**What it does not do:** Does not delete the service or its files.

**Undo:** Switch it off: the previous start type is restored. Restart to be sure.

**Exact change:**

```
HKLM\SYSTEM\CurrentControlSet\Services\PhoneSvc
    Start = 4 (Disabled), then the service is stopped
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/debloat.rs#L332)

## Printer Extensions and Notifications

**What it does:** Disables the service. Pop-ups from printers.

**What it does not do:** Does not delete the service or its files.

**Undo:** Switch it off: the previous start type is restored. Restart to be sure.

**Exact change:**

```
HKLM\SYSTEM\CurrentControlSet\Services\PrintNotify
    Start = 4 (Disabled), then the service is stopped
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/debloat.rs#L332)

## Routing and Remote Access

**What it does:** Disables the service. Turns the PC into a router or VPN server.

**What it does not do:** Does not delete the service or its files.

**Undo:** Switch it off: the previous start type is restored. Restart to be sure.

**Exact change:**

```
HKLM\SYSTEM\CurrentControlSet\Services\RemoteAccess
    Start = 4 (Disabled), then the service is stopped
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/debloat.rs#L332)

## Remote Registry

**What it does:** Disables the service. Lets other PCs edit your registry. Off is the safe state.

**What it does not do:** Does not delete the service or its files.

**Undo:** Switch it off: the previous start type is restored. Restart to be sure.

**Exact change:**

```
HKLM\SYSTEM\CurrentControlSet\Services\RemoteRegistry
    Start = 4 (Disabled), then the service is stopped
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/debloat.rs#L332)

## Retail Demo Service

**What it does:** Disables the service. Shop demo mode. Never needed.

**What it does not do:** Does not delete the service or its files.

**Undo:** Switch it off: the previous start type is restored. Restart to be sure.

**Exact change:**

```
HKLM\SYSTEM\CurrentControlSet\Services\RetailDemo
    Start = 4 (Disabled), then the service is stopped
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/debloat.rs#L332)

## Smart Card

**What it does:** Disables the service. Smart-card readers. Needed in some offices.

**What it does not do:** Does not delete the service or its files.

**Undo:** Switch it off: the previous start type is restored. Restart to be sure.

**Exact change:**

```
HKLM\SYSTEM\CurrentControlSet\Services\SCardSvr
    Start = 4 (Disabled), then the service is stopped
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/debloat.rs#L332)

## SSDP Discovery

**What it does:** Disables the service. Finds UPnP devices. Some routers use UPnP for game port forwarding.

**What it does not do:** Does not delete the service or its files. Do not disable it if you use that feature.

**Undo:** Switch it off: the previous start type is restored. Restart to be sure.

**Exact change:**

```
HKLM\SYSTEM\CurrentControlSet\Services\SSDPSRV
    Start = 4 (Disabled), then the service is stopped
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/debloat.rs#L332)

## Smart Card Device Enumeration

**What it does:** Disables the service. Goes with Smart Card.

**What it does not do:** Does not delete the service or its files.

**Undo:** Switch it off: the previous start type is restored. Restart to be sure.

**Exact change:**

```
HKLM\SYSTEM\CurrentControlSet\Services\ScDeviceEnum
    Start = 4 (Disabled), then the service is stopped
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/debloat.rs#L332)

## Sensor Service

**What it does:** Disables the service. Tablet sensors.

**What it does not do:** Does not delete the service or its files.

**Undo:** Switch it off: the previous start type is restored. Restart to be sure.

**Exact change:**

```
HKLM\SYSTEM\CurrentControlSet\Services\SensorService
    Start = 4 (Disabled), then the service is stopped
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/debloat.rs#L332)

## Sensor Monitoring Service

**What it does:** Disables the service. Light and tilt sensors, tablets only.

**What it does not do:** Does not delete the service or its files.

**Undo:** Switch it off: the previous start type is restored. Restart to be sure.

**Exact change:**

```
HKLM\SYSTEM\CurrentControlSet\Services\SensrSvc
    Start = 4 (Disabled), then the service is stopped
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/debloat.rs#L332)

## Remote Desktop Configuration

**What it does:** Disables the service. Goes with Remote Desktop.

**What it does not do:** Does not delete the service or its files. Do not disable it if you use that feature.

**Undo:** Switch it off: the previous start type is restored. Restart to be sure.

**Exact change:**

```
HKLM\SYSTEM\CurrentControlSet\Services\SessionEnv
    Start = 4 (Disabled), then the service is stopped
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/debloat.rs#L332)

## Internet Connection Sharing

**What it does:** Disables the service. Shares this PC's internet with others.

**What it does not do:** Does not delete the service or its files.

**Undo:** Switch it off: the previous start type is restored. Restart to be sure.

**Exact change:**

```
HKLM\SYSTEM\CurrentControlSet\Services\SharedAccess
    Start = 4 (Disabled), then the service is stopped
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/debloat.rs#L332)

## Print Spooler

**What it does:** Disables the service. Needed to print. Safe to disable on a PC with no printer. Also closes a long-running source of security bugs.

**What it does not do:** Does not delete the service or its files. Do not disable it if you use that feature.

**Undo:** Switch it off: the previous start type is restored. Restart to be sure.

**Exact change:**

```
HKLM\SYSTEM\CurrentControlSet\Services\Spooler
    Start = 4 (Disabled), then the service is stopped
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/debloat.rs#L332)

## Touch Keyboard and Handwriting Panel

**What it does:** Disables the service. Touch screens and pens only.

**What it does not do:** Does not delete the service or its files.

**Undo:** Switch it off: the previous start type is restored. Restart to be sure.

**Exact change:**

```
HKLM\SYSTEM\CurrentControlSet\Services\TabletInputService
    Start = 4 (Disabled), then the service is stopped
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/debloat.rs#L332)

## Remote Desktop Services

**What it does:** Disables the service. Lets you or others connect to this PC remotely. Keep it if you use Remote Desktop.

**What it does not do:** Does not delete the service or its files. Do not disable it if you use that feature.

**Undo:** Switch it off: the previous start type is restored. Restart to be sure.

**Exact change:**

```
HKLM\SYSTEM\CurrentControlSet\Services\TermService
    Start = 4 (Disabled), then the service is stopped
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/debloat.rs#L332)

## Remote Desktop port redirector

**What it does:** Disables the service. Goes with Remote Desktop.

**What it does not do:** Does not delete the service or its files. Do not disable it if you use that feature.

**Undo:** Switch it off: the previous start type is restored. Restart to be sure.

**Exact change:**

```
HKLM\SYSTEM\CurrentControlSet\Services\UmRdpService
    Start = 4 (Disabled), then the service is stopped
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/debloat.rs#L332)

## Wi-Fi Direct Services Connection Manager

**What it does:** Disables the service. Wi-Fi Direct to printers and TVs.

**What it does not do:** Does not delete the service or its files.

**Undo:** Switch it off: the previous start type is restored. Restart to be sure.

**Exact change:**

```
HKLM\SYSTEM\CurrentControlSet\Services\WFDSConMgrSvc
    Start = 4 (Disabled), then the service is stopped
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/debloat.rs#L332)

## Windows Media Player Network Sharing

**What it does:** Disables the service. Shares your media library on the network.

**What it does not do:** Does not delete the service or its files.

**Undo:** Switch it off: the previous start type is restored. Restart to be sure.

**Exact change:**

```
HKLM\SYSTEM\CurrentControlSet\Services\WMPNetworkSvc
    Start = 4 (Disabled), then the service is stopped
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/debloat.rs#L332)

## Windows Search indexer

**What it does:** Disables the service. Makes Start and Explorer searches instant. Without it search is slower but works.

**What it does not do:** Does not delete the service or its files. Do not disable it if you use that feature.

**Undo:** Switch it off: the previous start type is restored. Restart to be sure.

**Exact change:**

```
HKLM\SYSTEM\CurrentControlSet\Services\WSearch
    Start = 4 (Disabled), then the service is stopped
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/debloat.rs#L332)

## Wallet Service

**What it does:** Disables the service. Digital wallet.

**What it does not do:** Does not delete the service or its files.

**Undo:** Switch it off: the previous start type is restored. Restart to be sure.

**Exact change:**

```
HKLM\SYSTEM\CurrentControlSet\Services\WalletService
    Start = 4 (Disabled), then the service is stopped
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/debloat.rs#L332)

## Windows Error Reporting

**What it does:** Disables the service. Uploads crash reports. Crash Center reads the event log, not this service.

**What it does not do:** Does not delete the service or its files.

**Undo:** Switch it off: the previous start type is restored. Restart to be sure.

**Exact change:**

```
HKLM\SYSTEM\CurrentControlSet\Services\WerSvc
    Start = 4 (Disabled), then the service is stopped
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/debloat.rs#L332)

## Windows Remote Management

**What it does:** Disables the service. Remote administration. Not needed at home.

**What it does not do:** Does not delete the service or its files.

**Undo:** Switch it off: the previous start type is restored. Restart to be sure.

**Exact change:**

```
HKLM\SYSTEM\CurrentControlSet\Services\WinRM
    Start = 4 (Disabled), then the service is stopped
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/debloat.rs#L332)

## Parental Controls

**What it does:** Disables the service. Family safety rules.

**What it does not do:** Does not delete the service or its files.

**Undo:** Switch it off: the previous start type is restored. Restart to be sure.

**Exact change:**

```
HKLM\SYSTEM\CurrentControlSet\Services\WpcMonSvc
    Start = 4 (Disabled), then the service is stopped
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/debloat.rs#L332)

## Xbox Live Auth Manager

**What it does:** Disables the service. Sign-in for Xbox services. Games from the Store and Game Pass need it.

**What it does not do:** Does not delete the service or its files. Do not disable it if you use that feature.

**Undo:** Switch it off: the previous start type is restored. Restart to be sure.

**Exact change:**

```
HKLM\SYSTEM\CurrentControlSet\Services\XblAuthManager
    Start = 4 (Disabled), then the service is stopped
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/debloat.rs#L332)

## Xbox Live Game Save

**What it does:** Disables the service. Cloud saves for Xbox and Store games.

**What it does not do:** Does not delete the service or its files. Do not disable it if you use that feature.

**Undo:** Switch it off: the previous start type is restored. Restart to be sure.

**Exact change:**

```
HKLM\SYSTEM\CurrentControlSet\Services\XblGameSave
    Start = 4 (Disabled), then the service is stopped
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/debloat.rs#L332)

## Xbox Accessory Management

**What it does:** Disables the service. Xbox controller extras. Controllers still work as plain gamepads.

**What it does not do:** Does not delete the service or its files. Do not disable it if you use that feature.

**Undo:** Switch it off: the previous start type is restored. Restart to be sure.

**Exact change:**

```
HKLM\SYSTEM\CurrentControlSet\Services\XboxGipSvc
    Start = 4 (Disabled), then the service is stopped
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/debloat.rs#L332)

## Xbox Live Networking

**What it does:** Disables the service. Xbox party chat and multiplayer for Store games.

**What it does not do:** Does not delete the service or its files. Do not disable it if you use that feature.

**Undo:** Switch it off: the previous start type is restored. Restart to be sure.

**Exact change:**

```
HKLM\SYSTEM\CurrentControlSet\Services\XboxNetApiSvc
    Start = 4 (Disabled), then the service is stopped
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/debloat.rs#L332)

## Bluetooth Support Service

**What it does:** Disables the service. Needed for any Bluetooth device. Disable only on a PC with no Bluetooth.

**What it does not do:** Does not delete the service or its files. Do not disable it if you use that feature.

**Undo:** Switch it off: the previous start type is restored. Restart to be sure.

**Exact change:**

```
HKLM\SYSTEM\CurrentControlSet\Services\bthserv
    Start = 4 (Disabled), then the service is stopped
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/debloat.rs#L332)

## Diagnostics Hub collector

**What it does:** Disables the service. Developer diagnostics. Not used while gaming.

**What it does not do:** Does not delete the service or its files.

**Undo:** Switch it off: the previous start type is restored. Restart to be sure.

**Exact change:**

```
HKLM\SYSTEM\CurrentControlSet\Services\diagnosticshub.standardcollector.service
    Start = 4 (Disabled), then the service is stopped
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/debloat.rs#L332)

## WAP push message routing

**What it does:** Disables the service. Used by telemetry and mobile-style push messages.

**What it does not do:** Does not delete the service or its files.

**Undo:** Switch it off: the previous start type is restored. Restart to be sure.

**Exact change:**

```
HKLM\SYSTEM\CurrentControlSet\Services\dmwappushservice
    Start = 4 (Disabled), then the service is stopped
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/debloat.rs#L332)

## Windows Mobile Hotspot Service

**What it does:** Disables the service. Mobile hotspot from this PC.

**What it does not do:** Does not delete the service or its files.

**Undo:** Switch it off: the previous start type is restored. Restart to be sure.

**Exact change:**

```
HKLM\SYSTEM\CurrentControlSet\Services\icssvc
    Start = 4 (Disabled), then the service is stopped
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/debloat.rs#L332)

## Geolocation Service

**What it does:** Disables the service. Location for apps. Not needed on a desktop.

**What it does not do:** Does not delete the service or its files.

**Undo:** Switch it off: the previous start type is restored. Restart to be sure.

**Exact change:**

```
HKLM\SYSTEM\CurrentControlSet\Services\lfsvc
    Start = 4 (Disabled), then the service is stopped
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/debloat.rs#L332)

## Link-Layer Topology Discovery Mapper

**What it does:** Disables the service. Draws the network map. Not needed.

**What it does not do:** Does not delete the service or its files.

**Undo:** Switch it off: the previous start type is restored. Restart to be sure.

**Exact change:**

```
HKLM\SYSTEM\CurrentControlSet\Services\lltdsvc
    Start = 4 (Disabled), then the service is stopped
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/debloat.rs#L332)

## UPnP Device Host

**What it does:** Disables the service. Hosts UPnP devices on this PC. Not needed for games.

**What it does not do:** Does not delete the service or its files. Do not disable it if you use that feature.

**Undo:** Switch it off: the previous start type is restored. Restart to be sure.

**Exact change:**

```
HKLM\SYSTEM\CurrentControlSet\Services\upnphost
    Start = 4 (Disabled), then the service is stopped
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/debloat.rs#L332)

## Hyper-V Heartbeat

**What it does:** Disables the service. Only used inside a virtual machine.

**What it does not do:** Does not delete the service or its files.

**Undo:** Switch it off: the previous start type is restored. Restart to be sure.

**Exact change:**

```
HKLM\SYSTEM\CurrentControlSet\Services\vmicheartbeat
    Start = 4 (Disabled), then the service is stopped
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/debloat.rs#L332)

## Hyper-V Data Exchange

**What it does:** Disables the service. Only used inside a virtual machine.

**What it does not do:** Does not delete the service or its files.

**Undo:** Switch it off: the previous start type is restored. Restart to be sure.

**Exact change:**

```
HKLM\SYSTEM\CurrentControlSet\Services\vmickvpexchange
    Start = 4 (Disabled), then the service is stopped
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/debloat.rs#L332)

## Hyper-V Remote Desktop Virtualization

**What it does:** Disables the service. Only used inside a virtual machine.

**What it does not do:** Does not delete the service or its files.

**Undo:** Switch it off: the previous start type is restored. Restart to be sure.

**Exact change:**

```
HKLM\SYSTEM\CurrentControlSet\Services\vmicrdv
    Start = 4 (Disabled), then the service is stopped
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/debloat.rs#L332)

## Hyper-V Guest Shutdown

**What it does:** Disables the service. Only used inside a virtual machine.

**What it does not do:** Does not delete the service or its files.

**Undo:** Switch it off: the previous start type is restored. Restart to be sure.

**Exact change:**

```
HKLM\SYSTEM\CurrentControlSet\Services\vmicshutdown
    Start = 4 (Disabled), then the service is stopped
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/debloat.rs#L332)

## Hyper-V Time Synchronization

**What it does:** Disables the service. Only used inside a virtual machine.

**What it does not do:** Does not delete the service or its files.

**Undo:** Switch it off: the previous start type is restored. Restart to be sure.

**Exact change:**

```
HKLM\SYSTEM\CurrentControlSet\Services\vmictimesync
    Start = 4 (Disabled), then the service is stopped
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/debloat.rs#L332)

## Windows Insider Service

**What it does:** Disables the service. Insider preview builds.

**What it does not do:** Does not delete the service or its files.

**Undo:** Switch it off: the previous start type is restored. Restart to be sure.

**Exact change:**

```
HKLM\SYSTEM\CurrentControlSet\Services\wisvc
    Start = 4 (Disabled), then the service is stopped
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/debloat.rs#L332)

