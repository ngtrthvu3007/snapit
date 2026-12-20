# Security

Please report a vulnerability privately through
[GitHub security advisories](https://github.com/ngtrthvu3007/snapit/security/advisories/new),
not as a public issue. You'll get a reply within a week.

Only the latest release gets fixes. Download Snapit only from this repository's
[Releases](https://github.com/ngtrthvu3007/snapit/releases) page, and check it
against the release's `SHA256SUMS` file:

```sh
sha256sum -c SHA256SUMS --ignore-missing          # Linux
shasum -a 256 -c SHA256SUMS --ignore-missing      # macOS
```

Published releases are immutable and carry a GitHub attestation, so the GitHub
CLI can check a file too:
`gh release verify-asset <tag> <file> -R ngtrthvu3007/snapit`.

## What Snapit does

- No network access: no HTTP library, no update check, no analytics.
- Screenshots stay in memory until you copy or save them.
- On macOS, other programs can't trigger `--capture-screen` through the running
  app, so they can't borrow its Screen Recording permission.
- Release builds come from GitHub Actions, with actions pinned to commit SHAs.

Every file and permission is listed in
[What Snapit does on your computer](docs/your-computer.md); the latest review is in
[Security](docs/security.md).

For bugs that aren't security problems, please
[open an issue](https://github.com/ngtrthvu3007/snapit/issues/new/choose).
