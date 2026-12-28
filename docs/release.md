# Releases

GLic's launcher installs and updates the game from the releases of this repository. First give the game its new number, `version` in `Cargo.toml`, one higher than the latest [release](https://github.com/Krille360/AdventureGame/releases): the launcher only fetches what is newer. Then a tag with the same number is all it takes. If the two differ, nothing is built.

```sh
git tag -a client-alpha-0.11.2 -m "New: accounts through GLic, and servers with a database."
git push origin client-alpha-0.11.2
```

Without git at hand, do the same on GitHub: **Releases → Draft a new release**, write the tag under **Choose a tag** and create it, choose the branch to build from, write what is new, tick **Set as a pre-release** for an alpha, and publish. The files come a few minutes later, when everything is built.

`.github/workflows/release.yml` then tests and builds for Windows and Linux, and makes two releases from the same source, so that the game and the server fit together:

| Channel | Tag to push | Game | Server |
| --- | --- | --- | --- |
| alpha | `client-alpha-0.11.2` | `client-alpha-0.11.2`, a prerelease | `server-alpha-0.11.2`, a prerelease |
| beta | `client-beta-0.11.2` | `client-beta-0.11.2` | `server-beta-0.11.2` |
| stable | `client-0.11.2` | `client-0.11.2` | `server-0.11.2` |

What the tag (`-m`) or the release says is what players read in the launcher, so write it for them, short and in English. The hashes GLic wants are added below it.

## The product in GLic

| | |
| --- | --- |
| Id | `adventuregame`. The game asks for its servers by it, so it has to be the same as `PRODUCT` in `net/src/glic.rs` |
| Tag prefix | `client-` |
| File | `Eldoria-Client-{runtime}.zip` |
| Program | `eldoria.exe`, and `eldoria` on Linux |
| Git address | `https://github.com/Krille360/AdventureGame`. It is public, so GLic needs no Git token |
| Server package, under **Spelserver** | `Eldoria-Server-{runtime}.zip`, with the tag prefix `server-`. Without it no server can be made, and Pelican gets nothing to install. The names for Windows and Linux apart, and the Git address for the server, are left empty: GLic puts `win-x64` or `linux-x64` in place of `{runtime}`, and both are in this repository |

GLic takes every release that is marked as a prerelease for an alpha, whatever its tag says. That is why beta and stable must not be.

## What a computer has to have

GLic does not mind what a product is written in, but its launchers do not do the same:

- **On Windows** the launcher sees to .NET 11, Vulkan and the Visual C++ runtime before it installs anything, for every product. That cannot be turned off for one of them. Eldoria uses the last two: it draws with Vulkan 1.3 and nothing else. The runtime is not enough by itself, the driver of the graphics card has to know Vulkan too.
- **On Linux** the launcher installs nothing. The game carries everything inside but what a desktop has already: `libvulkan` with a driver for the card, `libX11` and `libcurl`, and `libXi` and `libasound` if they are there. Nothing may be added to that list without telling players.

## What the launcher does with the game's folder

The launcher writes down in `.glic-files` which files came with the game, and takes away those that a newer release does not have. What the game has put there itself, such as `logs/`, is not in that list and is left alone. The game therefore needs nothing in its zip but the program, and never writes over a file that came with it. On Windows it is started without a console.

## Where the game looks for GLic

First in the environment variable `ELDORIA_GLIC`, then in `GLIC_AUTH_API_URL` or `GLIC_AUTH_URL`, which a launcher can [set when it starts the game](glic.md#logged-in-by-the-launcher), then in `authApiUrl` in the `launcher-settings.json` of the launcher that installed it (in the game's own folder or up to four above it), and then at the address it was built with. What the launcher says only counts when it is `https`, or `http` on the same computer. That is `https://glic.natverkstjanst.se`, unless the repository has a variable called `GLIC_URL` (**Settings → Secrets and variables → Actions → Variables**) that says something else. `GLIC_PRODUCT` changes the product's id in the same way.

If the launcher has a `defaultServerId`, that server is chosen in the list the first time.
