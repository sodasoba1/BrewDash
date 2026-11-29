# Troubleshooting

| Message or symptom | What to check |
|---|---|
| **Could not connect** | Check IP/hostname and port, confirm the service is running and reachable from the TV, and check the server firewall. |
| **Host not found** | Check the hostname or try the server's LAN IP address. |
| **API key rejected** | Copy the key again and check for missing characters or spaces. |
| **The server redirects to HTTPS** | Enable HTTPS in the BrewDash service configuration. |
| **Not found here: check the base URL** | Check the base URL and ensure it matches the service URL Base and reverse-proxy path. |
| **Got a web page instead of the API** | Usually a wrong base URL or a proxy login page. |
| **The proxy wants a login** | Enter the reverse-proxy username and password in service settings. |
| **This address is Radarr, not Sonarr** | The address points to a different service than the selected integration. |

## Common network mistakes

- Do not enter localhost or 127.0.0.1; those addresses point to the TV itself.
- Make sure the service listens on an address reachable from other devices, not only loopback.
- Match the reverse-proxy path in BrewDash to the service's URL Base.
- Confirm the TV and server networks can communicate.
- On Windows, allow the service through the firewall for the local network.

## Phone page will not open

- Confirm the phone and TV are on the same local network.
- Disable mobile data temporarily if the phone is preferring cellular routing.
- Check for guest Wi-Fi or wireless client isolation.
- Scan the current QR code; an older session link may have expired.
- Ensure the router/firewall is not blocking the TV's temporary port.

## Interactive search is slow

Interactive searches query the configured indexers for releases. This can take a minute or longer depending on the indexers and server.

## Still stuck?

Open an [issue on GitHub](https://github.com/sodasoba1/BrewDash/issues). Include the BrewDash version, webOS version, affected screen and steps to reproduce. Do not post API keys, passwords, public IPs or private server details.
