# Startup and Services

Chooses what starts with Windows.

## Connected User Experiences and Telemetry

**What it does:** Sends usage data to Microsoft. Safe to set to Manual.

**What it does not do:** Sets it to Manual, not Disabled, so Windows can still start it when something needs it. Nothing is deleted.

**Undo:** Switch it on (automatic).

**Exact change:**

```
Service start type of "DiagTrack": Manual (on: Automatic)
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/startup.rs#L250)

## Fax

**What it does:** Never needed.

**What it does not do:** Sets it to Manual, not Disabled, so Windows can still start it when something needs it. Nothing is deleted.

**Undo:** Switch it on (automatic).

**Exact change:**

```
Service start type of "Fax": Manual (on: Automatic)
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/startup.rs#L259)

## Downloaded Maps Manager

**What it does:** Only needed by the Maps app.

**What it does not do:** Sets it to Manual, not Disabled, so Windows can still start it when something needs it. Nothing is deleted.

**Undo:** Switch it on (automatic).

**Exact change:**

```
Service start type of "MapsBroker": Manual (on: Automatic)
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/startup.rs#L251)

## Phone Service

**What it does:** Phone Link calling.

**What it does not do:** Sets it to Manual, not Disabled, so Windows can still start it when something needs it. Nothing is deleted.

**Undo:** Switch it on (automatic).

**Exact change:**

```
Service start type of "PhoneSvc": Manual (on: Automatic)
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/startup.rs#L260)

## Remote Registry

**What it does:** Lets other PCs edit your registry. Better off.

**What it does not do:** Sets it to Manual, not Disabled, so Windows can still start it when something needs it. Nothing is deleted.

**Undo:** Switch it on (automatic).

**Exact change:**

```
Service start type of "RemoteRegistry": Manual (on: Automatic)
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/startup.rs#L261)

## Retail Demo Service

**What it does:** Store demo mode. Never needed.

**What it does not do:** Sets it to Manual, not Disabled, so Windows can still start it when something needs it. Nothing is deleted.

**Undo:** Switch it on (automatic).

**Exact change:**

```
Service start type of "RetailDemo": Manual (on: Automatic)
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/startup.rs#L258)

## SysMain (Superfetch)

**What it does:** Preloads apps into RAM. Not useful on an SSD.

**What it does not do:** Sets it to Manual, not Disabled, so Windows can still start it when something needs it. Nothing is deleted.

**Undo:** Switch it on (automatic).

**Exact change:**

```
Service start type of "SysMain": Manual (on: Automatic)
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/startup.rs#L262)

## Touch Keyboard and Handwriting

**What it does:** Only for touch screens and pens.

**What it does not do:** Sets it to Manual, not Disabled, so Windows can still start it when something needs it. Nothing is deleted.

**Undo:** Switch it on (automatic).

**Exact change:**

```
Service start type of "TabletInputService": Manual (on: Automatic)
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/startup.rs#L264)

## Windows Search indexer

**What it does:** Indexes files in the background. Leave on if you search often.

**What it does not do:** Sets it to Manual, not Disabled, so Windows can still start it when something needs it. Nothing is deleted.

**Undo:** Switch it on (automatic).

**Exact change:**

```
Service start type of "WSearch": Manual (on: Automatic)
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/startup.rs#L263)

## Windows Error Reporting

**What it does:** Uploads crash reports to Microsoft.

**What it does not do:** Sets it to Manual, not Disabled, so Windows can still start it when something needs it. Nothing is deleted.

**Undo:** Switch it on (automatic).

**Exact change:**

```
Service start type of "WerSvc": Manual (on: Automatic)
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/startup.rs#L252)

## Xbox Live Auth Manager

**What it does:** Only needed for Xbox / Game Pass sign-in. Leave on if you use those.

**What it does not do:** Sets it to Manual, not Disabled, so Windows can still start it when something needs it. Nothing is deleted.

**Undo:** Switch it on (automatic).

**Exact change:**

```
Service start type of "XblAuthManager": Manual (on: Automatic)
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/startup.rs#L253)

## Xbox Live Game Save

**What it does:** Cloud saves for Xbox titles.

**What it does not do:** Sets it to Manual, not Disabled, so Windows can still start it when something needs it. Nothing is deleted.

**Undo:** Switch it on (automatic).

**Exact change:**

```
Service start type of "XblGameSave": Manual (on: Automatic)
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/startup.rs#L254)

## Xbox Accessory Management

**What it does:** Only for Xbox controllers and accessories.

**What it does not do:** Sets it to Manual, not Disabled, so Windows can still start it when something needs it. Nothing is deleted.

**Undo:** Switch it on (automatic).

**Exact change:**

```
Service start type of "XboxGipSvc": Manual (on: Automatic)
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/startup.rs#L256)

## Xbox Live Networking

**What it does:** Xbox networking features.

**What it does not do:** Sets it to Manual, not Disabled, so Windows can still start it when something needs it. Nothing is deleted.

**Undo:** Switch it on (automatic).

**Exact change:**

```
Service start type of "XboxNetApiSvc": Manual (on: Automatic)
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/startup.rs#L255)

## Geolocation Service

**What it does:** Location for apps. Not needed on a desktop.

**What it does not do:** Sets it to Manual, not Disabled, so Windows can still start it when something needs it. Nothing is deleted.

**Undo:** Switch it on (automatic).

**Exact change:**

```
Service start type of "lfsvc": Manual (on: Automatic)
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/startup.rs#L257)

