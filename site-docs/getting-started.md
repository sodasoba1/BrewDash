# Installation and first launch

## Requirements

BrewDash is for rooted LG webOS TVs. It requires webOS 4 or later, root access, the Homebrew Channel, and network access from the TV to each service.

## Download

1. Open [BrewDash Releases](https://github.com/sodasoba1/BrewDash/releases).
2. Download the ARM webOS package named <code>app.brewdash.soda_&lt;version&gt;_arm.ipk</code>.
3. Make the package accessible to the TV from USB or a local web server.

## Install through Homebrew Channel

1. Copy the IPK to USB or host it on your LAN.
2. Open Homebrew Channel.
3. Select and install the IPK.
4. Open BrewDash from the TV's app list.

## Install over SSH

Replace the placeholders with your package version and TV address:

~~~sh
scp -O app.brewdash.soda_<version>_arm.ipk root@<tv-address>:/tmp/brewdash.ipk
ssh root@<tv-address> "luna-send -i luna://com.webos.appInstallService/dev/install '{\"id\":\"app.brewdash.soda\",\"ipkUrl\":\"/tmp/brewdash.ipk\",\"subscribe\":true}'"
~~~

## First launch

A fresh install opens **Settings** because no services have been configured.

![Settings screen](https://raw.githubusercontent.com/sodasoba1/BrewDash/main/docs/screenshots/settings.png)

Each service has its own row and connection state. Configure only the services you use; the dashboard adapts to the integrations that are enabled.

The quickest setup method is **Set up with your phone**. Select it to display a QR code, scan it with a phone on the same network, then enter the service details in the browser. See [Phone and QR setup](phone-setup.md).

You can also edit every field on the TV using the remote and on-screen keyboard. See [Connecting services](services.md).

## Remote controls

| Input | Action |
|---|---|
| Arrows | Move focus |
| OK | Open or select |
| Hold OK (about half a second) | Open the current item's options |
| Back | Go back; from a section it opens the side menu |
| Play/Pause | Pause or resume SABnzbd downloads where supported |
| Colour keys | Open the options menu on supported remotes |
| Magic Remote | Point, click and scroll |

The side menu contains Dashboard, Calendar, SABnzbd, Radarr, Sonarr, Seerr, Pi-hole, My sites and Settings.

## Updating

Download and install a newer IPK from [Releases](https://github.com/sodasoba1/BrewDash/releases) using the same method. If moving to another TV or resetting app data, make sure you have the service addresses and credentials available.
