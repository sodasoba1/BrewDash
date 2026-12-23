# Phone setup and QR code

The phone companion lets you enter service addresses, API keys, online-list credentials and My sites from a phone instead of typing with the TV remote.

![BrewDash settings](https://raw.githubusercontent.com/sodasoba1/BrewDash/main/docs/screenshots/settings.png)

## Open the QR code

1. Connect the phone and TV to the same trusted local network.
2. Open **Settings** in BrewDash.
3. Select **Set up with your phone**.
4. BrewDash starts a temporary web page on the TV and displays a QR code.
5. Scan it with the phone camera and open the detected link.

The QR code contains a local URL for the TV, a temporary port and a session token. It is not a cloud link.

## How the QR flow works

~~~mermaid
flowchart TD
    A[Choose Set up with your phone] --> B[TV starts temporary LAN web server]
    B --> C[TV requests an available port]
    C --> D[TV creates a random session token]
    D --> E[TV displays QR code with local URL and token]
    E --> F[Phone scans QR on same network]
    F --> G[Phone opens page hosted by TV]
    G --> H[Phone loads masked settings]
    H --> I[Enter details and Save and test]
    I --> J[Phone sends changes to TV]
    J --> K[TV saves settings and tests service]
    K --> L[Result appears on phone and TV]
~~~

The server binds to a private IPv4 address on the TV and asks the operating system for an available high-numbered port. A fresh random 16-byte token is generated for the session and added to the QR URL as a query parameter.

## Enter settings from the phone

![Service configuration](https://raw.githubusercontent.com/sodasoba1/BrewDash/main/docs/screenshots/settings-service.png)

1. Expand the service you want to configure.
2. Enter its host, port, base URL, HTTPS option and API key as required.
3. Select **Save and test**.
4. Wait for the connection result, shown on the phone page and TV.

The page also includes **Online lists** (TMDB and Trakt keys), **My sites** (add local pages), and **Type on the TV** (send text to an active search field).

![Online list settings](https://raw.githubusercontent.com/sodasoba1/BrewDash/main/docs/screenshots/online-lists.png)

## One app at a time

While you fill in an app's settings on the TV, choose **Phone** on the on-screen keyboard. The QR code there opens a page with the settings of that app only:

1. What you already entered on the TV is filled in.
2. The page says where to find the key, or which login the app wants.
3. **Save and test** saves to the TV, closes the keyboard and shows the result on the phone. The page stays open, so you can correct something and try again.

It has its own address and token, cannot see or change any other app, and closes when you leave that app's settings on the TV.

## Typing a search or a single field

**Phone** on the keyboard in a search box opens a page with one text box instead. What you send is typed in on the TV and submitted.

## How credentials are handled

The phone page receives a settings snapshot, but not the full saved API keys or passwords.

- Existing API keys are masked; only the final identifying characters are shown.
- Saved passwords are not sent back to the phone page.
- New credentials are sent from the phone to the TV when submitted.
- The TV saves the values locally and runs the connection test.
- The browser is not sent the full saved secret in response.

A blank field is treated as keeping the existing value. Enter a replacement value when you want to change a key.

## Session lifetime and network

- The URL is session-specific. Start phone setup again on the TV if the link expires.
- The companion server stops after **15 minutes without a request**.
- Requests with a missing or incorrect token are rejected.
- The page uses no-store caching and a no-referrer policy.
- Guest Wi-Fi isolation, client isolation or a firewall may prevent the phone reaching the TV's temporary port.

## Security note

The companion page is served over **HTTP, not HTTPS**. The token controls access to the temporary page but does not encrypt traffic. Use this feature only on a trusted local network. Do not expose or port-forward the temporary port to the internet.

## If the QR link will not open

1. Confirm the phone is on the same LAN as the TV, not mobile data or an isolated guest network.
2. Scan the QR code currently displayed by BrewDash.
3. Check that the router or firewall allows phone-to-TV local connections.
4. If the page says the link expired, start phone setup again on the TV.
