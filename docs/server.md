# The Eldoria server

One program, for Windows and Linux, that lets people play together. It needs no graphics card. Accounts are kept by **GLic**, and everything else in a file beside the server, or in a MySQL or MariaDB database if you would rather have that.

## Before the first start

The server has to be known to GLic, or nobody can come in:

1. In GLic, under `/admin` → **Produkter**, there has to be a product for the game. The game asks for the one with the id `adventuregame`, and finds no servers for any other.
2. Under **Servrar → Ny server**, make a server for that product and provision it. In Pelican, make an **Install-token** instead and go on [there](#in-pelican).
3. Put the two files that come out of it, `server-identity.json` and `server-private.pem`, in the server's folder. The second is the server's own key: give it to nobody, and never use it for two servers at once.

The server reads its id, its product and GLic's address from `server-identity.json` (`serverId`, `productId` and `authApiUrl`). What is missing there can be said with `--product` and `--glic`. Without either, GLic is at `https://glic.natverkstjanst.se`, or wherever was decided when the program was built.

An official server that GLic can reach from the internet is shown in everybody's list. The server tells GLic its port every minute, and GLic tries it: the log says whether it got through, and whether the server is in the list. The server works out its address itself, or is told in `host`. A server that only has a private address is never in the list, and those who are near it write its address instead.

**If the list is empty**, the game says so when GLic did not answer or does not know the game. Otherwise look in the server's log:

| It says | |
| --- | --- |
| GLic was told that this server is at … on a private network | the server could not work out its public address. Say it in `host`, or **Public address** in Pelican: `spel.example.se:4747` |
| GLic cannot get through to port … | open the port in the router and the firewall. If the router has another port outside, write it in `host`: `spel.example.se:4800` |
| GLic has not put this server in the game's list | it is not an official one. See to that in GLic, in `/admin` under **Servrar** |
| GLic could not be told who is here | GLic does not answer, or does not accept what the server says. What is wrong stands after it |

The server is called what it is called in GLic, so the name need not be written again. It stands in `server-identity.json` if GLic has put it there (`name`), and otherwise comes with the list a minute after GLic has seen the server from the internet. On a private network, where there is no list, the log says so if the name is missing, and `set name` gives it one.

The computer's clock has to be right within two minutes, or GLic refuses what the server says.

## Start it

Take `eldoria-server.exe` or `eldoria-server` from a release or from the build, or build it with Rust 1.87 or later and a C compiler:

```sh
cargo build --release -p eldoria-server
```

**Windows:** double-click `eldoria-server.exe`, or run it in a terminal. Windows asks once whether it may use the network: allow it.

**Linux:**

```sh
chmod +x eldoria-server
./eldoria-server
```

It listens on **TCP port 4747**. For players outside your own network, forward that port in the router to the computer the server runs on, and let it through the firewall (`sudo ufw allow 4747/tcp`, for instance). The players' computers have to reach GLic as well, at `https://glic.natverkstjanst.se`.

## In Pelican

`pelican/egg-eldoria.yaml` is an egg for [Pelican](https://pelican.dev). It gets everything from GLic: the program, the server's identity and its key. The files above need not be moved by hand.

1. In the panel's admin area, choose **Eggs → Import → URL** and give it `https://raw.githubusercontent.com/Krille360/AdventureGame/server/pelican/egg-eldoria.yaml`, or import the file itself. The node has to be x86_64.
2. In GLic, make the server under `/admin` → **Servrar**, and then an **Install-token** for it. The product needs `Eldoria-Server-{runtime}.zip` as its server package, see [releases](release.md#the-product-in-glic).
3. Make a server with the egg, and paste the token. The installation will not go through without one. A token is good once and for an hour, so make it just before. 512 MB of memory is plenty: the world takes about 130 MB, and sixteen players some 40 more.
4. Start it.

| Variable | |
| --- | --- |
| **GLic install token** | may stay where it is once it is used up. A reinstall with the same token keeps the server's key and fetches the newest server. With a new token the server gets a new key |
| **GLic address** | has to begin with `https`, unless it is on a private network. The node has to reach it |
| **Update at start** | fetches a newer server from GLic whenever it starts. After a release, press **Restart** in the panel, or let a schedule do it every night: until then nobody who has the new game gets in |
| **Public address** | the setting `host`: if players should find the server under a name of its own, or if the log says that GLic was told a private address |
| **Name** | empty: what the server is called in GLic. Only write here if it is to be called something else. A name given with `set name` in the console comes before GLic's: write `set name` and nothing more to be rid of it |
| **Password**, **Players** | win over what `set` has written down. Leave them empty to decide with `set` in the console |
| **Database** | empty for SQLite, or the JDBC connection string of a database made in the panel |
| **Manager port** | empty for no manager, since the console understands all [orders](#the-manager). Otherwise give the server a second port and write its number here. The console then shows the address with the key: put the node's own address in place of `127.0.0.1`. It is not encrypted, so keep that port away from the internet |

The order `restart` starts the same server again. Only the panel's own Restart fetches a new one.

If a server from an older egg says that it needs a token, make one and reinstall: heroes, settings and the world stay.

## Join it

Press **Play** on the title page and log in with your GLic account, the same as in the launcher, or make a **New account** there. A launcher that [says who you are](glic.md#logged-in-by-the-launcher) saves you that. Otherwise it is asked for once: the computer remembers who you are until you press **Log out**. Your password is not written down anywhere.

Then choose a server. **Official** has the ones GLic knows of. Any other is added under **Unofficial**, with **Add Server** and its address: `127.0.0.1` on the same computer, the computer's address on the same network (`192.168.…`), or a public address or domain name. Add `:port` if it is not 4747. If it has a password of its own, the game asks for it when one joins. A star puts a server under **Favorites** as well. The game keeps them in `online.txt` among its other files, without passwords.

Then choose one of your heroes on that server, or make a new one and go straight into the world. The game has to be the very same version as the server: see [Updates](#updates).

In the game, **Enter** opens the chat and **Tab** shows who is there. Walk up to another player, or choose them in the list, to ask them into your party or challenge them to a duel.

## Heroes live on the server

A hero is kept by the server and not on the player's computer. Log in on any computer and the hero stands where you left it, with everything it owns. An account has room for twelve heroes, and no two heroes on a server share a name.

The game tells the server about the hero every second while there are changes and when it leaves. If the game, the connection or the server fails, a few seconds are lost at most. Death is final: the server crosses the hero out and writes down how they fell.

### Presets

How a character looks can be kept as a preset, to make new heroes after. Press the bookmark where a hero is made, or **Save as preset** beside a hero one has. A preset has the figure, the clothes, the class and the name, but nothing the hero owns or can do.

Presets are kept in two places: on this server, by account, and on the player's computer, in `presets/` among the game's other files. When one comes in, each place is given what it lacks. So a preset made on one computer is there on the next, and from there it comes along to every other server one joins. If the same preset has been changed in two places, the newest counts. One that is deleted leaves a trace of when that was, and goes from the other places as one comes to them.

There is room to make sixty.

## Settings

All settings lie in the database. Change them in the [manager](#the-manager), or with `set` where the server runs. An option on the command line comes before them, for that time only.

| Setting | Option | |
| --- | --- | --- |
| `name` | `--name` | what the server is called, if not what [GLic calls it](glic.md#what-the-server-is-called) |
| `motd Welcome to Eldoria.` | `--motd` | a greeting to everybody who arrives |
| `address 0.0.0.0` | `--address` | where to listen, `::` for IPv6 |
| `port 4747` | `--port` | |
| `password` | `--password` | a password for the server itself, besides everybody's account. Empty lets everybody in |
| `players 16` | `--players` | 1 to 64 |
| `wild on` | `--wild off` | whether players can hurt each other outside the towns. There is no duel about it: a hero who falls to another player in the wild is dead for good. Those in the same party cannot hurt each other |
| `pvp off` | `--pvp` | the same in towns. Duels are always possible, and nobody dies of them |
| `newcomers on` | `--newcomers off` | whether those who have never been here are let in. Turn it off once your friends are in |
| `strict on` | `--strict` | whether a game that says what cannot be so is sent away, or only written about in the log |
| `voices on` | `--voices off` | whether [players hear each other speak](#voices) |
| `ears on` | `--ears off` | whether the people in the world [hear what is said to them](#voices). It takes 90 MB of memory from the first time somebody does |
| `loud off` | `--loud` | whether the log tells of everything that did not add up, down to a loaf two people bought at once |
| `lease 14` | `--lease` | how many days, as people outside count them, a rented shop waits for a tenant who does not come. 0 is for ever |
| `download` | `--download` | where to find the right version, if it is not in the launcher. It is told to everybody who has another |
| `host` | `--host` | where players find the server, such as `spel.example.se:4747`, if the server [does not find that out itself](glic.md#what-the-server-asks). Without a port, it is the one the server listens on |
| `manager 127.0.0.1:4748` | `--manager` | where the manager answers, or `off` |
| `glic`, `product` | `--glic`, `--product` | where GLic is and what the game is called there, if `server-identity.json` does not say it or is wrong |
| | `--database` | see below |
| | `--dir` | the server's folder |

## Where everything is kept

The one thing that cannot stand in the database is where it is. That stands in `server.txt`, which is written at the first start:

```
database sqlite:eldoria.db
```

This is a file of SQLite in the server's folder, and needs nothing else. To use MySQL 8 or MariaDB instead, make a database and a user for it, and write:

```
database mysql://USER:PASSWORD@HOST:3306/DATABASE
```

Signs such as `@`, `:` or a space in the password are written as in a web address: `%40`, `%3A`, `%20`. The server makes its tables by itself, and their names begin with `eldoria_`, so they can live among others. Each server needs a database of its own. If the database is out of reach for a while the world goes on, and what has happened is written down when it is back. The line to a database on another computer is not encrypted, so keep it on your own network.

| Table | |
| --- | --- |
| `settings` | the settings above |
| `players` | who has been here: account, gamertag, address, and when they came first and last. No e-mail addresses and no passwords |
| `heroes` | every hero, with whose it is |
| `presets` | how characters look, kept to make heroes after, with whose they are. One without a look has been deleted |
| `fallen` | the heroes who are no more |
| `banned` | accounts and addresses that are not let in |
| `world` | the hour, the weather, the shops, the quest board and everything else that is the same for all |

| Also in the folder | |
| --- | --- |
| `server.txt` | where the database is |
| `server-identity.json`, `server-private.pem` | who the server is at GLic |
| `manager.txt` | the key to the manager |
| `logs/` | what has happened, see [below](#logs) |

**To make a backup**, stop the server and copy the folder, or take a dump of the MySQL database. **To move the server**, take the folder along. **To begin a new world with the same heroes**, stop the server and empty the table `eldoria_world`, for instance with `sqlite3 eldoria.db "DELETE FROM eldoria_world"`.

**From a server before GLic:** the first start takes in `accounts/`, `world.txt`, `fallen.txt`, the settings in `server.txt` and the addresses in `banned.txt`, and puts the files themselves in `before-database/`. The old accounts were only that server's, so it does not know whose they are at GLic. When somebody has logged in once, write `move HERO GAMERTAG`, or press **Give away** in the manager, and the hero is theirs.

## Logs

`logs/` in the server's folder has everything the server has said, with the time in UTC and more than is shown in the console:

| | |
| --- | --- |
| `latest.log` | since the server was started |
| `2026-07-31.log` | one for each day. After 14 days they are thrown away |

There stand who came and went, what was refused and why, what the database and GLic answered, every fallen hero, how long the world needs for each moment, and, if something breaks, where in the program it did. No passwords, e-mail addresses, tickets or keys are written there, and what looks like one is struck out. Gamertags, chat and players' network addresses are, so read a log through before you show it to somebody.

The game keeps logs as well, in `logs/` where it is installed, or among its other files if nothing can be written there: `latest.log` for this time and `previous.log` for the time before. If something went wrong for a player, the two together tell the most.

## The manager

The server is run from a page in your browser. When it starts it prints an address such as `http://127.0.0.1:4748/#` and a long key. Open that address on the same computer. On Windows the page opens by itself the first time.

There you can

- **close for an update**, at once or after a warning, and open again,
- restart or stop the server,
- see who plays, where they are and how much the server doubts their game, and give, kick or ban,
- read the log, talk to everybody, change the settings, the hour and the weather,
- see everybody who has been here, and who rents which shop.

The manager answers only on the computer the server runs on. To reach it from elsewhere, go through SSH: `ssh -L 4748:127.0.0.1:4748 you@server`, and open the address at home. `--manager 0.0.0.0:4748` would open it to everybody on the network, with only the key in the way and nothing encrypted.

Every line about a player begins with their gamertag, whichever hero it is about: `[Krille] Mira has arrived (1 of 16)`.

Everything can also be typed where the server runs, or in the manager's log after a `/`:

| Write | |
| --- | --- |
| `list` | who is there |
| `say TEXT` | speak to everybody |
| `kick NAME [WHY]`, `ban NAME`, `unban NAME` | `NAME` is a gamertag, a hero, an account's number or an address |
| `move HERO GAMERTAG` | gives a hero to somebody else who has been here |
| `give NAME THING N` | gold, `exp`, or anything one can carry by the name it has in the game's tables. `send NAME X Z` puts somebody somewhere else |
| `set SETTING VALUE` | changes one of the settings |
| `time 0-24`, `weather clear\|windy\|overcast\|rain\|storm` | |
| `siege TOWN` | a host of monsters sets out for that town at once, as strong as those who play are. It happens by itself as well, very seldom |
| `close [MINUTES] [WHY]`, `open` | sends everybody away and lets nobody in, until it is opened again |
| `restart [MINUTES]`, `stop [MINUTES]` | writes everything down first |
| `version` | which version of the game is let in |

## Updates

A game and a server fit together only when they are built from the same source. Both show their version, `0.11.2-` and eight signs that change with every change to the game. Somebody who has another is told so, and gets the right one by starting the game from the launcher. Every [release](release.md) has a game and a server that fit together.

1. Put the new server beside the old one and call it `eldoria-server-new.exe`, or `eldoria-server-new` on Linux.
2. Press **Restart** in the manager, or write `restart 5` to give everybody five minutes.
3. Everybody is warned, their heroes are saved, and they are sent away. The new server takes the old one's place. The old one is kept as `eldoria-server-old`.
4. Those who have the new game get in again. The others are told to start it from the launcher.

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

- **Players:** where they are, how they look, their weapons, skills, horses, umbrellas, meals, tents and fires, and the companions who go with them. Players see their own level. A pitched tent expires two real hours after placement, including time away.
- **Monsters, wild animals and dragons:** in the wild, in camps and in dungeons, with their attacks and their deaths. Aurelion's pact and her raids are the same for all. Everybody who does more than a twentieth of the damage gets the whole experience, gold and quest credit, and can carve the body for themselves. So does everybody in the party who stands within 90 metres, but a party [shares the experience](#what-is-shared). Uncarved monster bodies last up to 15 minutes.
- **Townsfolk and guards:** where they walk, what they say, who is hurt and who is dead. Whoever breaks the law is hunted by the guards on everybody's screen.
- **Shops:** the goods on the shelves, what is sold out, and when somebody has died and the shop is closed.
- **Your own shop:** a room that somebody has rented is theirs. Others can walk in, see how it is furnished and buy what lies there, even while the owner is away. The landlord comes at every dawn and takes the rent, first from the till and then from the purse. After three days without it the locks are changed, and the goods go back in the tenant's bag. Townsfolk only come, and rent is only due, on days when the tenant is in the world. A tenant who stays away for two weeks loses the lease and gets everything in the shop back.
- **Rooms at the inns:** each is let to one hero at a time, for a day. The door opens for whoever has the key, and from within.
- **What players build:** houses, palisades, gates, wells and lantern posts out in the country. Anybody can bring wood and stone and lend a hand. Everybody can have 40, four of them unfinished, and there is room for 400 in a world. Only whoever marked it out can take it down again. What a hero who is no more has built stands where it stood, without what was only begun. Towns and lands that grow out of it have the same names for everybody.
- **The quest board:** the same notes for everybody, and each of them about something that is so in the world: who was attacked and by what, what a town is out of, who sits in a camp or at the bottom of a dungeon. What somebody brings for a note goes to where it was needed. A contract somebody takes is gone from the board, and a party sees what its members are doing.
- **Chests, coffers, ore, trees, stones and herbs:** taken once, by whoever comes first. Those who stand within 25 metres of a chest that is opened have a share of what is in it. Most supplies return after a few game days. Glowcaps return nearby after 20 real minutes. The server keeps their deadlines and new positions in the world save.
- **The non-player adventurers of the Guild:** where they are, their levels, their standing in the arena and whether they live.
- **The arena:** one bout at a time in the ring, and others can watch.
- **The hour, the weather and the chat.**

Each hero keeps their own guild memberships, notes, standing and law record, the chests they keep their belongings in, and the training dummies in the yard.

A **party** has room for six. All experience anybody in it earns is shared out equally among them, wherever they are and whatever it was for: a kill worth 100 gives two who go together 50 each. Gold, goods and quests are each one's own. The list at the side shows everybody's level and life.

**No map shows another player**, not even one in the same party. Whoever wants to meet has to say where they are, and walk there: a party moves nobody. The server does not tell a game where those are who are more than 600 metres away or on another floor, only how they fare.

A **duel** is over when somebody has lost, given up or walked 90 metres away. Nobody dies of one: whoever loses is knocked out, comes to after a while and gets up again. When it is over it is over, and those two are to each other what they were before.

## How it works

`net/` holds the messages, `server/` the server, `game/src/play/online/` the player's side.

The server does not simulate every blow. It keeps the heroes, the world's memory and the hour, and it moves everybody who lives in the world.

Everything that moves belongs to a group: a camp, a dungeon floor, a village, a herd, a dragon. **The server owns them all.** It has the whole world in it, the same as the game has but without pictures, and thinks for the monsters, animals, dragons, townsfolk, guards and adventurers there. For that it keeps a *double* of each player, who stands where the player stands, so that somebody near them can see them, talk to them, chase them and strike them. A game is only told of the groups near its own hero and draws them where the server says they are. When a hero strikes one of them, the game says so, and the server decides what came of it.

The villages live on when nobody is there. People go out to work in the morning and come home again, and the server decides once a second what becomes of those nobody sees: now and then somebody is attacked, and some of them do not come back. Those who do tell the Guild, and a note about it hangs on the board. The log says so under `errand`. When a player is within 150 m, it is not decided but happens, before their eyes.

The same goes for the trade. The villages grow, gather and catch things, and wagons take them to the towns, where the shops make bread, potions and swords out of them. Merchants drive between the towns, wherever there is a road. All of it goes on by itself, whether anybody plays or not, and the log says so under `wagon`: who set out with what, what was sold, and what came for them on the way. If nobody drives any more, the shelves of that town grow empty and dear. Nine coaches take people between the towns until dusk, in the same way.

Villages and towns grow. Where there is plenty in the barn, or on the shelves, somebody wants to move there sooner or later, and those who live there build them a house with a street to its door, of wood and stone that they have carried home or that has come on a wagon. A village builds itself a store too, where whoever comes by can buy what grows there and sell wood and stone to those who build, then lays stones around its well, and in the end puts up a palisade with a gate wherever a road goes through. It takes them two or three days for each, and longer if something is missing. The log says so under `house`: where they begin, and when it is done. Whatever is finished stays, and the next one in the same place takes longer to be wanted. When a player is near it is built before their eyes.

Players build in the same way, out in the country. The server looks at the ground itself before it lets somebody mark out a plot, counts the wood and stone that is brought, and lets nobody strike faster than one can. The log says under `build` what somebody marks out or takes down, and the console says when something is finished and when a town begins.

Once in a long while a whole host of monsters comes for a town: by day, when two players or more of level 3 or higher are near it, and never a town whose guards have fallen. A bell rings, and all who play are told by the Adventure Guild that there is an Emergency Quest. They come down the road in three waves, and whoever leads them comes last. Guards gather by the gate and hold some of them up, everybody else goes indoors, and those who get past run off with what they find in the shops. Whoever helps to beat them has gold, experience and standing for it if two thirds of them are kept from it. If all players leave, the server decides how it ends. The console says when it begins and how it went, and the log says under `siege` how much of what is missing from which shop.

Orcs settle in the wilds as well, at most in three places at a time and far from roads and houses. They begin with a tent and a fire, and if nobody does anything about it there is a palisade, a hut, a tower and somebody who gives the orders within ten days. The roads near them are more dangerous than others. When all of them have fallen at the same time the place stands empty and rots, and after two weeks grass grows there. The console says when they come, when they are driven out and when nothing is left.

Monsters without a home also turn up now and then around whoever goes about in the country, and are gone again when nobody is near.

Some things are still worked out where the player sits, so that they answer at once:

- whether a blow hits the hero, so what one sees is what one gets,
- the hero's own companions, their horse and their pets,
- the opponent in the ring while a bout lasts. An adventurer is lent to the game for that, and given back.

A dungeon lies in a place of its own, and the way there is a flight of stairs that stands in both places alike: under the gate, and before the first floor. Whoever walks down is moved from the one to the other half way, where both look the same, and the game says so in its next message. The server knows the plan of every flight (`lore/src/wells.rs`) and counts the way through it as the few steps it is, so nobody is taken for a cheat on the stairs, and two who meet there see each other although one of them has gone over and the other has not.

The world has a thread of its own and moves thirty times a second. It takes less than a thousandth of a second for each player there. If it ever breaks, the log says where, and it is made anew after three seconds. Until then the players' own programs move what is near them, and nobody has to leave.

What a hero has is the server's to say. The game shows at once what came of something, and tells the server what was done: bought this, carved that, handed in a quest. `lore/src/deeds.rs` works it out again from the server's own books, and if the sums differ the game is put right. The shops, the board, the rent and the gifts one is born with are worked out on the server alone. `lore/` holds the tables and the rules that both sides use.

## Voices

Whoever holds `Ctrl` in the game speaks, or whoever has chosen to leave the microphone open and says something. Those within about 30 metres hear it from where the speaker stands, fainter the farther off they are, and their party hears it wherever they are. The server passes it on and keeps none of it: a voice is in no log, no database and no file. It takes about 3 kB a second for each one who speaks, to each one who hears.

Whoever looks at one of the people in the world while they speak is answered. The server listens for that, with a small model that writes down speech ([`server/ears/`](https://github.com/Krille360/AdventureGame/tree/klient/server/ears)). It is baked into the program, asks nobody on the internet, and needs no graphics card. It has a thread of its own, so that nobody else in the world waits for it, and takes about half a second for a question. If the computer is slower than that it listens less carefully, and if too many speak at the same time some have to say it again. What was said is only told to the one who said it, and the log says no more than what kind of question it was, and only in that player's own log.

It understands English: greetings, the way to any town, village, guild, inn or shop, what there is for news, what time it is, and so on (`lore/src/talk.rs`). The same can be written on the page that opens when one talks to somebody.

Either of the two can be turned off, in the manager or with `set voices off` and `set ears off`.

## How safe it is

Passwords and e-mail addresses are only ever sent to GLic. The server never sees them.

To come in, the game asks GLic for a ticket. It is good once, for a short while, for that server and for a number the game has just made up. The server hands it in, signed with its own key, and GLic tells who has come, whether they are banned and whether they have a licence. GLic's signed receipt goes to the game, which checks it: a server that cannot show one is still possible to play on, but the game says so. A ticket for an official server is only asked for when one has come to the address GLic gives for it.

Once a minute the server tells GLic which accounts are there, and sends away those GLic says may not play any more. When GLic is out of reach nobody new gets in, and those who are inside play on.

What a launcher hands over when it starts the game is not written down. When one logs in in the game itself, it keeps what it needs to log in again in `login.txt` among its other files. Windows locks that file to whoever is logged in there, and on Linux only the user can read it.

After twelve wrong server passwords or tickets in ten minutes an address has to wait.

### Cheating

The server does not take the game's word for it. A changed game cannot

- give itself gold, experience, goods, gear, clothes from a shop, skills, ranks or finished quests, or pay less than something costs,
- kill something faster than its hero can at the very best, from far away, twice, or before it has come back to life,
- strike harder than its hero can, or show itself to others as stronger than it is,
- open a chest, dig out ore or fell a tree that is somewhere else, or that somebody has emptied already,
- run faster than one can, or turn up where no road, stairs or waystone leads,
- fill the shops, write notes for the board, or move into somebody else's shop.

Whatever cannot be so is refused and put right, and leaves a line with a `?` in the log. Whoever goes on is sent away, unless `strict` is off. Doubt is forgotten after a while, so a bad line or an unlucky moment does no harm.

What it cannot see is what happens inside a fight. A changed game can still ignore blows that hit its own hero, aim by itself, or fight as well as the best player could without a pause. If somebody never seems to bleed, ban them.

### The connection

What the game says to GLic is encrypted as soon as GLic has an `https` address. On a plain `http` address, passwords can be read by whoever listens, and the game therefore refuses such an address anywhere but on a private network.

Chat, voices and heroes are not encrypted and can be read or heard by whoever can listen on the network between the players and the server.

## Whose work is in it

The server listens with the small English model of [Whisper](https://github.com/openai/whisper), which OpenAI has published under this licence:

```
MIT License

Copyright (c) 2022 OpenAI

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```
