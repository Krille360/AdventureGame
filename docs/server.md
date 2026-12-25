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

Choose **Play Online** on the title page and write:

- **Server:** `127.0.0.1` on the same computer, the computer's address on the same network (`192.168.…`), or your public address or domain name. Add `:port` if it is not 4747.
- **Account** and **Password:** your own on this server. The first time, press **New account**; after that, **Log in**. The game remembers the server and the account, never the password.
- **Server password:** only if whoever runs the server has set one.

Then choose one of your heroes on that server, or make a new one. The game and the server must be built from the same protocol version, and say so if they are not.

In the game, **Enter** opens the chat and **Tab** shows who is there. Walk up to another player, or choose them in the list, to ask them into your party or challenge them to a duel.

## Heroes live on the server

An online hero is kept by the server and not on the player's computer. Log in from any computer and the hero stands where you left it, with everything it owns. An account has room for twelve heroes, and no two heroes on a server share a name.

Heroes you play alone still lie on your own computer, under **Singleplayer** on the title page. They cannot be taken to a server, and online heroes cannot be played alone.

The game tells the server about the hero every few seconds and when it leaves. If the game, the connection or the server fails, a few seconds are lost at most. Death is as final as when playing alone: the server moves the hero to `fallen.txt`.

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
| `pvp off` | `--pvp` | whether players can hurt each other everywhere. Duels are always possible, and losing to a player is never the end of a hero |
| `newcomers on` | `--newcomers off` | whether new accounts can be made. Turn it off once your friends are in |
| | `--dir` | where everything below is kept |

## What it keeps

| In the folder | |
| --- | --- |
| `accounts/` | one folder for each account, with `account.txt` and a file for each hero. The folders are named with numbers, since not every letter can stand in a file's name |
| `world.txt` | the hour, the weather, the shops, the quest board and everything else that is the same for all |
| `fallen.txt` | the heroes who are no more |
| `server.txt` | the settings |

**To make a backup**, copy the folder. **To move the server**, take the folder along. **To begin a new world with the same heroes**, stop the server and delete `world.txt`.

## While it runs

| Write | |
| --- | --- |
| `list` | who is there |
| `say TEXT` | speak to everybody |
| `kick NAME` | send somebody out |
| `unlock ACCOUNT` | for somebody who has forgotten their password: takes it away. Whoever chooses **New account** with that name next gets the heroes in it, so let them do it at once |
| `time 0-24`, `weather clear\|windy\|overcast\|rain\|storm` | |
| `stop` | writes everything down, tells the players and closes |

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

- **Players:** where they are, how they look, their weapons, skills, horses, umbrellas, meals, tents and fires, and the companions who go with them.
- **Monsters, wild animals and dragons:** in the wild, in camps and in dungeons, with their attacks and their deaths. Aurelion's pact and her raids are the same for all. Everybody who does more than a twentieth of the damage gets the whole experience, gold and quest credit, and can carve the body for themselves. So does everybody in the party who stands within 90 metres.
- **Townsfolk and guards:** where they walk, what they say, who is hurt and who is dead. Whoever breaks the law is hunted by the guards on everybody's screen.
- **Shops:** the goods on the shelves, what is sold out, and when somebody has died and the shop is closed.
- **Your own shop:** a room that somebody has rented is theirs. Others can walk in, see how it is furnished and buy what lies there, and the money goes in the till even while the owner is away.
- **The quest board:** the same notes for everybody. A contract somebody takes is gone from the board, and a party sees what its members are doing.
- **Chests, coffers, ore, trees, stones and herbs:** taken once, by whoever comes first. Those who stand within 25 metres of a chest that is opened have a share of what is in it. Everything grows back or is filled on the days it would when playing alone.
- **The other adventurers of the Guild:** where they are, their levels, their standing in the arena and whether they live.
- **The arena:** one bout at a time in the ring, and others can watch.
- **The hour, the weather and the chat.**

What stays each hero's own: their story, contracts, standing and law record, the chests they keep their belongings in, and the training dummies in the yard.

A **party** has room for six. Its members see each other on the map and in the list at the side. A **duel** is over when somebody has lost, given up or walked 90 metres away. Nobody dies of one.

## How it works

`net/` holds the messages, `server/` the server, `game/src/play/online/` the player's side.

The server does not simulate the world. It keeps the heroes, the world's memory and the hour, and knows who moves what. Everything that moves belongs to a group: a camp, a dungeon floor, a village, a herd, a dragon. A group belongs to the first player who comes near, and is handed over when they leave or somebody else is much closer. The other players' programs see ghosts of what is in it and send their blows to the owner. Whether a blow hits a hero is decided on that hero's own computer, so what one sees is what one gets.

What does not move, such as stock, chests and felled trees, is told to the server as changes with the same names as in a saved game, and the server tells everybody else. `net/src/world.rs` says which names are the world's and which are the hero's.

## How safe it is

Passwords are never sent and never written down. The server keeps a lock that can check a password but not tell it, and the game proves that it knows the password without saying it. After twelve wrong ones in ten minutes the address has to wait.

The rest is not encrypted: chat and heroes can be read by whoever can listen on the network between the players and the server. The server also trusts the game. It limits sizes, the pace of messages and what can be said about others' monsters, but a changed game could cheat. It is made for friends, not for strangers with something to win.
