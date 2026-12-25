# The Eldoria server

One small program, for Windows and Linux, that lets people play together. It needs no graphics card, no database and no other files.

## Start it

Take `eldoria-server.exe` or `eldoria-server` from the build, or build it with Rust 1.87 or later:

```sh
cargo build --release -p eldoria-server
```

**Windows:** double-click `eldoria-server.exe`, or run it in a terminal. Windows asks once whether it may use the network: allow it.

**Linux:**

```sh
chmod +x eldoria-server
./eldoria-server --name "My server" --password secret
```

It listens on **TCP port 4747**. For players outside your own network, forward that port in the router to the computer the server runs on, and let it through the firewall (`sudo ufw allow 4747/tcp`, for instance).

## Join it

Choose **Play Online** beside a hero on the title page and write the address: `127.0.0.1` on the same computer, the computer's address on the same network (`192.168.…`), or your public address or domain name. Add `:port` if it is not 4747. The game and the server must be built from the same protocol version, and say so if they are not.

In the game, **Enter** opens the chat and **Tab** shows who is there.

## Settings

The first start writes `server.txt` in the folder it was started from. Change it and start again. Options on the command line win over the file.

| Line in `server.txt` | Option | |
| --- | --- | --- |
| `name Eldoria` | `--name` | what the server is called |
| `motd Welcome to Eldoria.` | `--motd` | a greeting to everybody who arrives |
| `address 0.0.0.0` | `--address` | where to listen, `::` for IPv6 |
| `port 4747` | `--port` | |
| `password` | `--password` | empty lets everybody in |
| `players 16` | `--players` | 1 to 64 |
| `pvp off` | `--pvp` | whether players can hurt each other. Losing to a player is never the end of a hero |
| | `--dir` | where `server.txt` and `world.txt` are kept |

`world.txt` holds the hour and the weather. It is written every minute and when the server is stopped with `stop`.

While it runs one can write `list`, `say TEXT`, `kick NAME`, `time 0-24`, `weather clear|windy|overcast|rain|storm` and `stop`.

As a service with systemd:

```ini
[Unit]
Description=Eldoria server
After=network-online.target

[Service]
ExecStart=/opt/eldoria/eldoria-server --dir /var/lib/eldoria
DynamicUser=yes
StateDirectory=eldoria
Restart=on-failure

[Install]
WantedBy=multi-user.target
```

## What is shared

- Heroes: where they are, how they look, their weapons, skills, horses, umbrellas and meals.
- Monsters in the wild, in camps and in dungeons, with their attacks and their deaths. Everybody who does more than a twentieth of the damage gets the whole experience, gold and quest credit, and can carve the body for themselves.
- Healing and blessings on those who stand near.
- The hour, the weather and the chat.

Not shared, so that everyone has their own: townsfolk, shops, quests, chests, ore and trees, wild animals, dragons, companions, the other adventurers of the Guild, and the arena.

## How it works

`net/` holds the messages, `server/` the server, `game/src/play/online.rs` the player's side.

The server does not simulate the world. It knows who is there, what the hour is, and who moves which monsters. A camp, a dungeon floor or a lone monster belongs to the first player who comes near, and is handed over when they leave or somebody else is much closer. The other players' programs see those monsters as ghosts and send their blows to the owner. Whether a blow hits a hero is decided on that hero's own computer, so what one sees is what one gets.

Heroes are saved on the player's own computer, in the same files as when playing alone, and death is just as final.

This also means that the server trusts the game. It limits sizes, speeds of messages and what can be said about others' monsters, but a changed game could cheat. Passwords and chat are not encrypted. It is made for friends, not for strangers with something to win.
