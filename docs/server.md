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

Then choose one of your heroes on that server, or make a new one. The game has to be the very same version as the server: see [Updates](#updates).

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
| `strict on` | `--strict` | whether a game that says what cannot be so is sent away, or only written about in the log |
| `loud off` | `--loud` | whether the log tells of everything that did not add up, down to a loaf two people bought at once |
| `lease 14` | `--lease` | how many days, as people outside count them, a rented shop waits for a tenant who does not come. 0 is for ever |
| `download` | `--download` | where to find the right version. It is told to everybody who has another |
| `manager 127.0.0.1:4748` | `--manager` | where the manager answers, or `off` |
| | `--dir` | where everything below is kept |

## What it keeps

| In the folder | |
| --- | --- |
| `accounts/` | one folder for each account, with `account.txt` and a file for each hero. The folders are named with numbers, since not every letter can stand in a file's name |
| `world.txt` | the hour, the weather, the shops, the quest board and everything else that is the same for all |
| `fallen.txt` | the heroes who are no more |
| `banned.txt` | accounts and addresses that are not let in |
| `server.txt` | the settings |
| `manager.txt` | the key to the manager |

**To make a backup**, copy the folder. **To move the server**, take the folder along. **To begin a new world with the same heroes**, stop the server and delete `world.txt`.

## The manager

The server is run from a page in your browser. When it starts it prints an address such as `http://127.0.0.1:4748/#` and a long key. Open that address on the same computer. On Windows the page opens by itself the first time.

There you can

- **close for an update**, at once or after a warning, and open again,
- restart or stop the server,
- see who plays, where they are and how much the server doubts their game, and give, kick or ban,
- read the log, talk to everybody, change the settings, the hour and the weather,
- take away a forgotten password, and see who rents which shop.

The manager answers only on the computer the server runs on. To reach it from elsewhere, go through SSH: `ssh -L 4748:127.0.0.1:4748 you@server`, and open the address at home. `--manager 0.0.0.0:4748` would open it to everybody on the network, with only the key in the way and nothing encrypted.

Everything can also be typed where the server runs, or in the manager's log after a `/`:

| Write | |
| --- | --- |
| `list` | who is there |
| `say TEXT` | speak to everybody |
| `kick NAME [WHY]`, `ban NAME`, `unban NAME` | `NAME` is a hero, an account or an address |
| `unlock ACCOUNT` | for somebody who has forgotten their password: takes it away. Whoever chooses **New account** with that name next gets the heroes in it, so let them do it at once |
| `give NAME THING N` | gold, `exp`, or anything one can carry by the name it has in the game's tables. `send NAME X Z` puts somebody somewhere else |
| `set SETTING VALUE` | changes a line in `server.txt` |
| `time 0-24`, `weather clear\|windy\|overcast\|rain\|storm` | |
| `close [MINUTES] [WHY]`, `open` | sends everybody away and lets nobody in, until it is opened again |
| `restart [MINUTES]`, `stop [MINUTES]` | writes everything down first |
| `version` | which version of the game is let in |

## Updates

A game and a server fit together only when they are built from the same source. Both show their version, `9.0.0-` and eight signs that change with every change to the game. Somebody who has another is told so, and where to find the right one if `download` says it.

1. Put the new server beside the old one and call it `eldoria-server-new.exe`, or `eldoria-server-new` on Linux.
2. Press **Restart** in the manager, or write `restart 5` to give everybody five minutes.
3. Everybody is warned, their heroes are saved, and they are sent away. The new server takes the old one's place. The old one is kept as `eldoria-server-old`.
4. Those who have the new game get in again. The others are told to fetch it.

To do it by hand, **Close for update**, change what you like, and open again.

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
- **Your own shop:** a room that somebody has rented is theirs. Others can walk in, see how it is furnished and buy what lies there, even while the owner is away. The landlord comes at every dawn and takes the rent, first from the till and then from the purse. After three days without it the locks are changed, and the goods go back in the tenant's bag. Townsfolk only come, and rent is only due, on days when the tenant is in the world. A tenant who stays away for two weeks loses the lease and gets everything in the shop back.
- **The quest board:** the same notes for everybody. A contract somebody takes is gone from the board, and a party sees what its members are doing.
- **Chests, coffers, ore, trees, stones and herbs:** taken once, by whoever comes first. Those who stand within 25 metres of a chest that is opened have a share of what is in it. Everything grows back or is filled on the days it would when playing alone.
- **The other adventurers of the Guild:** where they are, their levels, their standing in the arena and whether they live.
- **The arena:** one bout at a time in the ring, and others can watch.
- **The hour, the weather and the chat.**

What stays each hero's own: their story, contracts, standing and law record, the chests they keep their belongings in, and the training dummies in the yard.

A **party** has room for six. Its members see each other on the map and in the list at the side. A **duel** is over when somebody has lost, given up or walked 90 metres away. Nobody dies of one.

## How it works

`net/` holds the messages, `server/` the server, `game/src/play/online/` the player's side.

The server does not simulate every blow. It keeps the heroes, the world's memory and the hour, and knows who moves what. Everything that moves belongs to a group: a camp, a dungeon floor, a village, a herd, a dragon. A group belongs to the first player who comes near, and is handed over when they leave or somebody else is much closer. The other players' programs see ghosts of what is in it and send their blows to the owner. Whether a blow hits a hero is decided on that hero's own computer, so what one sees is what one gets.

What a hero has is the server's to say. The game shows at once what came of something, and tells the server what was done: bought this, carved that, handed in a quest. `lore/src/deeds.rs` works it out again from the server's own books, and if the sums differ the game is put right. The shops, the board, the rent and the gifts one is born with are worked out on the server alone. `lore/` holds the tables and the rules that both sides use.

## How safe it is

Passwords are never sent and never written down. The server keeps a lock that can check a password but not tell it, and the game proves that it knows the password without saying it. After twelve wrong ones in ten minutes the address has to wait.

### Cheating

The server does not take the game's word for it. A changed game cannot

- give itself gold, experience, goods, gear, skills, ranks or finished quests, or pay less than something costs,
- kill something faster than its hero can at the very best, from far away, twice, or before it has come back to life,
- strike harder than its hero can, or show itself to others as stronger than it is,
- open a chest, dig out ore or fell a tree that is somewhere else, or that somebody has emptied already,
- run faster than one can, or turn up where no road, stairs or waystone leads,
- fill the shops, write notes for the board, or move into somebody else's shop.

Whatever cannot be so is refused and put right, and leaves a line with a `?` in the log. Whoever goes on is sent away, unless `strict` is off. Doubt is forgotten after a while, so a bad line or an unlucky moment does no harm.

What it cannot see is what happens inside a fight. A changed game can still ignore blows that hit its own hero, aim by itself, or fight as well as the best player could without a pause. If somebody never seems to bleed, ban them.

### The connection

Chat and heroes are not encrypted and can be read by whoever can listen on the network between the players and the server.
