# Installation and first launch

BrewDash is distributed as a webOS **IPK** package. The simplest desktop installation route is the community-maintained **webOS Dev Manager** application. You can also install through Homebrew Channel or over SSH.

!!! warning "Rooted TV required"
    BrewDash is a native app intended for rooted LG webOS TVs with Homebrew Channel installed. Installing webOS Dev Manager on your computer does not root the TV or remove that requirement.

## Before you start

- LG webOS TV running webOS 4 or later.
- Root access and Homebrew Channel working on the TV.
- TV and computer connected to a network that allows them to communicate.
- The latest ARM package from [BrewDash Releases](https://github.com/sodasoba1/BrewDash/releases).

The release package is named like:

```text
app.brewdash.soda_<version>_arm.ipk
```

Download the IPK to your computer. Do not extract it.

## Method 1 — webOS Dev Manager (desktop app)

[webOS Dev Manager](https://github.com/webosbrew/dev-manager-desktop) is a community desktop application for managing rooted or Developer Mode webOS TVs. It can connect to a rooted TV and install a local IPK without requiring you to run the install commands manually. It is available for Windows, macOS and Linux; download the installer for your operating system from the [latest releases](https://github.com/webosbrew/dev-manager-desktop/releases/latest).

![webOS Dev Manager installed apps view](https://user-images.githubusercontent.com/830358/215522298-eadebc84-661b-40ad-b6a9-9379710f88dc.png)

1. Install and open **webOS Dev Manager** on your computer.
2. Add your TV as a device. For a rooted TV, choose the rooted/SSH connection option offered by your version of Dev Manager.
3. Enter the TV's LAN IP address and the SSH connection details that already work for your rooted TV. Use the SSH username and authentication method configured on your device; do not assume the Developer Mode credentials apply to a rooted connection.
4. Save the device and use the manager's connection/test action to confirm it can reach the TV.
5. Open the TV's **Apps** view.
6. Choose **Install** and select the downloaded `.ipk` file from your computer. If the app asks for an install destination or confirmation, use the normal local-IPK install flow.
7. Wait for the install operation to finish. BrewDash should then appear in the TV's app list.
8. Launch BrewDash on the TV.

The Dev Manager interface can change between releases. If a button or label differs, use the current upstream [Dev Manager README](https://github.com/webosbrew/dev-manager-desktop#readme) as the reference. Dev Manager is a third-party community tool, not an LG application.

!!! note "Developer Mode is a different connection type"
    The Dev Manager also supports TVs using LG Developer Mode. That is not the installation route described here: BrewDash's supported setup requires a rooted TV with Homebrew Channel. Do not substitute the Developer Mode `prisoner` connection for your rooted SSH connection.

## Method 2 — Homebrew Channel

1. Copy the downloaded IPK to a USB drive, or make it available from a local network location accessible to the TV.
2. Open **Homebrew Channel** on the TV.
3. Choose the option to install an IPK from the available file location.
4. Select the BrewDash package and confirm installation.
5. Return to the TV app launcher and open BrewDash.

The exact file-picker wording depends on the Homebrew Channel version.

## Method 3 — SSH

Use this method if SSH access to the rooted TV is already configured. The commands below assume the TV is available through an SSH host alias or hostname.

Copy the package:

```sh
scp -O app.brewdash.soda_<version>_arm.ipk root@<tv-address>:/tmp/brewdash.ipk
```

Install it through webOS:

```sh
ssh root@<tv-address> "luna-send -i luna://com.webos.appInstallService/dev/install '{\"id\":\"app.brewdash.soda\",\"ipkUrl\":\"/tmp/brewdash.ipk\",\"subscribe\":true}'"
```

Replace `<version>` and `<tv-address>` with your package version and TV address. The SSH user shown above is an example for a rooted setup; use the account configured on your TV.

## First launch

A fresh installation opens **Settings** because no services have been configured.

![BrewDash settings screen](https://raw.githubusercontent.com/sodasoba1/BrewDash/main/docs/screenshots/settings.png)

Configure only the services you use. Select **Save and test** after entering each service's details. A successful test reports the connection and, where available, the service version.

You can configure settings with the TV remote, or use **Set up with your phone** to scan a QR code and enter details in a browser. See [Connecting services](services.md) and [Phone and QR setup](phone-setup.md).

## Remote controls

| Input | Action |
|---|---|
| Up / Down / Left / Right | Move focus through menus, cards and lists. |
| OK | Open or select the focused item. |
| Hold OK (about half a second) | Open the options: of the screen, of a dashboard card, or of an entry in the side menu. |
| Back | Go back; from a section, open the side navigation. |
| Play/Pause | Pause or resume SABnzbd downloads on supported screens. |
| Colour keys | Open options on supported remotes. |
| Magic Remote | Point, click and scroll where supported. |

![BrewDash side navigation](https://raw.githubusercontent.com/sodasoba1/BrewDash/main/docs/screenshots/rail.png)

## Updating BrewDash

1. Download the newer ARM IPK from [Releases](https://github.com/sodasoba1/BrewDash/releases).
2. Install it over the existing BrewDash installation using the same method.
3. Launch BrewDash and check the version under **Settings → About BrewDash**.

Your settings stay when you install over the old version. The TV can keep showing the old launcher icon for a while after an update; if it does not change, uninstall BrewDash and install it again (this removes its settings).

An update is not the same as a clean reinstall. If you are moving to another TV or resetting app data, keep a record of your service addresses and credentials first.

## If installation fails

- Confirm you downloaded the ARM webOS IPK, not a source archive.
- Confirm the TV is rooted and Homebrew Channel is installed.
- In Dev Manager, check that the selected device is the correct TV and its connection test succeeds.
- Check that the IPK download completed and the file ends in `.ipk`.
- If the TV accepts the package but BrewDash does not appear or launch, see [Troubleshooting](troubleshooting.md).

