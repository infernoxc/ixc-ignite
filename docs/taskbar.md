# Taskbar

Changes the taskbar settings that Windows itself has, one by one or as a ready-made style.

## Accent colour on the taskbar

**What it does:** Paints the taskbar in your Windows accent colour. Needs the dark colour.

**What it does not do:** Does not pick the accent colour itself; choose that in Windows Settings.

**Undo:** Reset writes back the value you had, or removes it if there was none.

**Exact change:**

```
HKCU\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize
    ColorPrevalence (DWORD): 0 = Off, 1 = On
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/taskbar.rs#L48)

## Icon position

**What it does:** Where Start and your app icons sit.

**What it does not do:** Does not move the taskbar to another edge of the screen. Windows 11 only.

**Undo:** Reset writes back the value you had, or removes it if there was none.

**Exact change:**

```
HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced
    TaskbarAl (DWORD): 0 = Left, 1 = Centre
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/taskbar.rs#L35)

## Hide the taskbar automatically

**What it does:** It slides away until you move the pointer to the screen edge.

**What it does not do:** Does not remove the taskbar.

**Undo:** Reset writes back the value you had, or removes it if there was none.

**Exact change:**

```
The Windows taskbar call SHAppBarMessage(ABM_SETSTATE) with ABS_AUTOHIDE.
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/taskbar.rs#L38)

## Unread badges on buttons

**What it does:** The small counters, for example on chat apps.

**What it does not do:** Does not turn off notifications.

**Undo:** Reset writes back the value you had, or removes it if there was none.

**Exact change:**

```
HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced
    TaskbarBadges (DWORD): 0 = Off, 1 = On
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/taskbar.rs#L40)

## Taskbar and Start colour

**What it does:** Windows mode: changes the taskbar and Start, not your apps.

**What it does not do:** Does not change the colour of your apps.

**Undo:** Reset writes back the value you had, or removes it if there was none.

**Exact change:**

```
HKCU\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize
    SystemUsesLightTheme (DWORD): 0 = Dark, 1 = Light
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/taskbar.rs#L47)

## Group the buttons of one app

**What it does:** Whether several windows of an app share one button.

**What it does not do:** Does not close or reorder windows. Needs Windows 11 version 22H2 or newer with this option.

**Undo:** Reset writes back the value you had, or removes it if there was none.

**Exact change:**

```
HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced
    TaskbarGlomLevel (DWORD): 0 = Always, 1 = When full, 2 = Never
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/taskbar.rs#L39)

## Show desktop corner

**What it does:** Click the far corner of the taskbar to see the desktop.

**What it does not do:** Win+D still works.

**Undo:** Reset writes back the value you had, or removes it if there was none.

**Exact change:**

```
HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced
    TaskbarSd (DWORD): 0 = Off, 1 = On
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/taskbar.rs#L44)

## End task in the right-click menu

**What it does:** Close a frozen app straight from its taskbar button.

**What it does not do:** Ending a task loses unsaved work in that app. Needs a recent Windows 11.

**Undo:** Reset writes back the value you had, or removes it if there was none.

**Exact change:**

```
HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced\TaskbarDeveloperSettings
    TaskbarEndTask (DWORD): 0 = Off, 1 = On
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/taskbar.rs#L42)

## Flashing buttons

**What it does:** An app may flash its button to ask for attention.

**What it does not do:** Does not turn off notifications or sounds.

**Undo:** Reset writes back the value you had, or removes it if there was none.

**Exact change:**

```
HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced
    TaskbarFlashing (DWORD): 0 = Off, 1 = On
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/taskbar.rs#L41)

## Where app buttons appear

**What it does:** With a taskbar on every screen.

**What it does not do:** Does nothing with one screen, or with Main only.

**Undo:** Reset writes back the value you had, or removes it if there was none.

**Exact change:**

```
HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced
    MMTaskbarMode (DWORD): 0 = All taskbars, 1 = Main and its screen, 2 = Its screen only
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/taskbar.rs#L46)

## Taskbar on every screen

**What it does:** A taskbar on your other monitors too.

**What it does not do:** Does nothing with one screen.

**Undo:** Reset writes back the value you had, or removes it if there was none.

**Exact change:**

```
HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced
    MMTaskbarEnabled (DWORD): 0 = Main only, 1 = Every screen
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/taskbar.rs#L45)

## Search

**What it does:** The search box next to Start.

**What it does not do:** Search still works from Start and with Win+S.

**Undo:** Reset writes back the value you had, or removes it if there was none.

**Exact change:**

```
HKCU\Software\Microsoft\Windows\CurrentVersion\Search
    SearchboxTaskbarMode (DWORD): 0 = Hidden, 1 = Icon only, 2 = Search box
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/taskbar.rs#L36)

## Seconds in the clock

**What it does:** Shows 12:30:45 instead of 12:30. Uses a little more power.

**What it does not do:** Does not change the time or date format.

**Undo:** Reset writes back the value you had, or removes it if there was none.

**Exact change:**

```
HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced
    ShowSecondsInSystemClock (DWORD): 0 = Off, 1 = On
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/taskbar.rs#L43)

## Task view button

**What it does:** The button that shows all open windows and desktops.

**What it does not do:** Win+Tab still works.

**Undo:** Reset writes back the value you had, or removes it if there was none.

**Exact change:**

```
HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced
    ShowTaskViewButton (DWORD): 0 = Hide, 1 = Show
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/taskbar.rs#L37)

## Classic style

**What it does:** Icons on the left, a button for every window, clock with seconds.

**What it does not do:** Settings that are not part of this style stay as they are.

**Undo:** Reset all taskbar changes.

**Exact change:**

```
Icon position = Left
Search = Icon only
Task view button = Show
Group the buttons of one app = Never
Unread badges on buttons = On
Flashing buttons = On
Seconds in the clock = On
Show desktop corner = On
Hide the taskbar automatically = Off
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/taskbar.rs#L53)

## Clean style

**What it does:** Centred and quiet: no search, no Task view, no badges.

**What it does not do:** Settings that are not part of this style stay as they are.

**Undo:** Reset all taskbar changes.

**Exact change:**

```
Icon position = Centre
Search = Hidden
Task view button = Hide
Group the buttons of one app = Always
Unread badges on buttons = Off
Flashing buttons = On
Seconds in the clock = Off
Show desktop corner = On
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/taskbar.rs#L54)

## Gaming style

**What it does:** Left, no search or Task view, nothing flashing during a match, End task on right-click.

**What it does not do:** Settings that are not part of this style stay as they are.

**Undo:** Reset all taskbar changes.

**Exact change:**

```
Icon position = Left
Search = Hidden
Task view button = Hide
Group the buttons of one app = When full
Unread badges on buttons = Off
Flashing buttons = Off
End task in the right-click menu = On
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/taskbar.rs#L55)

## Windows 11 style

**What it does:** Centred icons, search box, one button per app: how Windows 11 comes.

**What it does not do:** Settings that are not part of this style stay as they are.

**Undo:** Reset all taskbar changes.

**Exact change:**

```
Icon position = Centre
Search = Search box
Task view button = Show
Group the buttons of one app = Always
Unread badges on buttons = On
Flashing buttons = On
Seconds in the clock = Off
Show desktop corner = On
Hide the taskbar automatically = Off
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/taskbar.rs#L52)

