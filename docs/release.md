# Releases

GLic's launcher installs and updates the game from the releases of this repository. First give the game its new number, `version` in `Cargo.toml`, one higher than the latest [release](https://github.com/Krille360/AdventureGame/releases): the launcher only fetches what is newer. Then a tag with the same number is all it takes. If the two differ, nothing is built.

```sh
git tag -a client-alpha-0.11.0 -m "New: accounts through GLic, and servers with a database."
git push origin client-alpha-0.11.0
```

Without git at hand, do the same on GitHub: **Releases → Draft a new release**, write the tag under **Choose a tag** and create it, choose the branch to build from, write what is new, tick **Set as a pre-release** for an alpha, and publish. The files come a few minutes later, when everything is built.

`.github/workflows/release.yml` then tests and builds for Windows and Linux, and makes two releases from the same source, so that the game and the server fit together:

| Channel | Tag to push | Game | Server |
| --- | --- | --- | --- |
| alpha | `client-alpha-0.11.0` | `client-alpha-0.11.0`, a prerelease | `server-alpha-0.11.0`, a prerelease |
| beta | `client-beta-0.11.0` | `client-beta-0.11.0` | `server-beta-0.11.0` |
| stable | `client-0.11.0` | `client-0.11.0` | `server-0.11.0` |

What the tag (`-m`) or the release says is what players read in the launcher, so write it for them, short and in English. The hashes GLic wants are added below it.

## The product in GLic

| | |
| --- | --- |
| Id | `eldoria` |
| Tag prefix | `client-` |
| File | `Eldoria-Client-{runtime}.zip` |
| Program | `eldoria.exe`, and `eldoria` on Linux |
| Server package, under **Spelserver** | `Eldoria-Server-win-x64.zip` or `Eldoria-Server-linux-x64.zip`, with the prefix `server-` |

## Where the game looks for GLic

First in the environment variable `ELDORIA_GLIC`, then in `authApiUrl` in the `launcher-settings.json` of the launcher that installed it (in the game's own folder or up to four above it), and then at the address it was built with. That is `http://10.100.1.56:8080` until the repository has a variable called `GLIC_URL` (**Settings → Secrets and variables → Actions → Variables**), for instance `https://glic.natverkstjanst.se`. `GLIC_PRODUCT` changes the product's id in the same way.

If the launcher has a `defaultServerId`, that server is chosen in the list the first time.
