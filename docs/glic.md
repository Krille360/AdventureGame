# What is said to GLic

GLic keeps the accounts, the licences, the list of servers and the files the launcher hands out. The game and the server speak to it over HTTPS, in JSON. This is everything they use, as it is in the code: `net/src/glic.rs` has all of it, and `server/examples/glic.rs` answers the same way for tests.

It is written after GLic's own guide, *Utveckla produkter med GLic*, and the records in `GLic.Shared`, `AuthModels.cs`, as the owner gave them on 26 December 2026. GLic goes by them and not by this page: when the owner has newer ones, this page is what changes. GLic itself is at `https://glic.natverkstjanst.se`. What it answers without a login has been looked at there on 26 December 2026: `jwks`, `servers/official` and `store/products`. Everything else has only been tried against the small one.

Names of fields are written as here. Times are whole seconds since 1970. An account's number is a GUID in small letters, with hyphens and without braces.

## Coming in

```mermaid
sequenceDiagram
    participant P as Game
    participant G as GLic
    participant S as Server
    P->>G: POST /v1/auth/login, or /refresh
    G-->>P: accessToken, refreshToken
    P->>S: Hello
    S-->>P: Door: the server's id, the product, the build, a number for the password
    P->>G: POST /v1/tickets (serverId, clientNonce)
    G-->>P: ticket
    P->>S: Login: ticket, clientNonce, build
    S->>G: POST /v1/tickets/redeem, signed
    G-->>S: allowed, accountId, displayName, sessionReceipt
    S-->>P: Welcome: gamertag, sessionReceipt
    P->>P: checks the receipt with GLic's public key
```

## What the game asks

| | Sends | Gets |
| --- | --- | --- |
| `POST /v1/auth/register` | `email`, `displayName`, `password` (at least 8 signs) | `200` with `session`, or `202` when the e-mail address has to be confirmed first |
| `POST /v1/auth/login` | `email`, `password` | `accountId`, `displayName`, `accessToken`, `refreshToken`, `expiresAtUnix`, `entitlements` |
| `POST /v1/auth/refresh` | `refreshToken` | the same. The old `refreshToken` is used up |
| `POST /v1/auth/logout` | `refreshToken` | |
| `GET /v1/auth/jwks` | | `keys`, each with `algorithm` (`ES256`) and `publicKeyPem` |
| `GET /v1/servers/official?product=ID` | | `servers`, each with `id`, `name`, `hostHint` and `gamePort`, which counts when `hostHint` has no port of its own, and with `productId`, `isOfficial`, `isPublic`, `exposure`, `portReachable` and `lastHeartbeatAt`, which the game does not need. Only official ones that GLic sees from the internet: see [below](#who-is-in-the-list). Asked without logging in, and again every minute while one looks at the list: an address may ask 20 times a minute, for this and for tickets together |
| `POST /v1/tickets` | `serverId`, `clientNonce` (16 to 64 signs, new every time), and `Authorization: Bearer ACCESSTOKEN` | `ticket`, `ticketId`, `serverId`, `expiresAtUnix` |

A `401` to a ticket means that the access token is too old: get a new one and try once more. A `400`, `401` or `403` to a refresh means that one has to log in again. Anything else, or no answer at all, is no reason to forget who is logged in, and no reason to empty a list that is on the screen: what was known stays, and the page says that GLic did not answer.

GLic counts how often it is asked, and answers `429` to those who ask too much: 20 tickets a minute. Nothing is asked again and again without a pause.

## What the server asks

The server signs with ES256 (ECDSA on P-256 with SHA-256) and the key in `server-private.pem`. A signature is the 64 bytes of r and s, written as Base64Url without `=`. What is signed is the text in UTF-8, letter for letter:

```
redeem:     {serverId}|{ticket}|{clientNonce}|{requiredEntitlement}|{timestampUnix}
heartbeat:  heartbeat|{serverId}|{timestampUnix}|{accountIds with a comma between them}
update:     update-download|{serverId}|{timestampUnix}|{currentTag}
```

| | Sends | Gets |
| --- | --- | --- |
| `POST /v1/tickets/redeem` | `ticket`, `serverId`, `clientNonce`, `requiredEntitlement`, `timestampUnix`, `serverSignature` | `allowed`, `accountId`, `displayName`, `entitlements`, `sessionReceipt`, `licensedProduct`, or `errorCode` and `message` |
| `POST /v1/servers/heartbeat`, every minute | `serverId`, `timestampUnix`, `serverSignature`, `accountIds`, `gamePort`, `hostHint` | `ok`, `licensedAccounts`, `exposure`, `isPublic`, `portReachable`, `activeIp`, or `errorCode` and `message` |

`requiredEntitlement` is the product's id, `adventuregame`. The list in a heartbeat is sent even when nobody is there, and the signed text then ends with `|`. In an update both `currentTag` and the `|` before it are left out when there is no server yet. `gamePort` (1 to 65535) is the port players go to: the one in the setting `host` if it has one, and otherwise the one the server listens on. `hostHint` (255 signs at most) is where players find the server, and always has a port. Without it GLic answers `400` with `host_hint_required`: servers up to 0.11.4 only sent it when `host` was set. `protocol` can be `tcp` or `udp`. It is not sent, since Eldoria speaks TCP and that is what GLic takes for granted. None of them is signed, and neither is `platform`.

A server that has not been told in `host` works out its `hostHint` itself. The first of these that is a public address counts, and otherwise the first of them all: `SERVER_IP`, which a panel such as Pelican puts in the environment, `activeIp` in GLic's last answer, and the address the computer has on its own network. When the first `activeIp` changes what it would say, the server tells GLic at once and does not wait a minute. That `activeIp` is where the server came from is what its name says, and does not stand in GLic's guide. The server's clock may be two minutes wrong at most.

`exposure` goes by `hostHint` and not by where the server comes from. It is `public`, `public_unreachable` (GLic did not get through to `gamePort` there, which it tries every five minutes at most, and when `hostHint` changes), `local` (a private address: `10.…`, `192.168.…`, `172.16.…` to `172.31.…`, `100.64.…` to `100.127.…`, `.local` and the like) or `unknown` (no `hostHint` yet). The server writes in its log when it changes.

### Who is in the list

**The game has to ask for itself by its id at GLic, which is `adventuregame`** (`PRODUCT` in `net/src/glic.rs`). To `eldoria` the real GLic answers `404`, and up to 0.11.4 that is what the game asked for: it never found a server. Without any product GLic answers for CivSim.

`GET /v1/servers/official` leaves out, without a word, every server that is not official, that is not allowed any more, or whose `exposure` is not `public`. To be in the list, a server has to

1. tell GLic a public address in `hostHint`. It may still reach GLic over a network they share,
2. have its port open, so that GLic gets through to `gamePort`,
3. be an official one at GLic.

The server's log says which of them is missing.

**Codes:** `server_revoked`, `clock_skew`, `invalid_server_signature`, `server_key_in_use`, `host_hint_required`, `invalid_ticket`, `ticket_mismatch`, `ticket_used`, `account_banned`, `email_not_verified`, `missing_license`. What they mean to a player stands in `explain()` in `net/src/glic.rs`.

**Two things stand neither in GLic's guide nor in `AuthModels.cs`**, and are what is most likely: that `serverSignature` is written as Base64Url, the way tokens are, and what the fields in `server-identity.json` are called, `name` among them, if it is there at all. If GLic answers `invalid_server_signature`, or the server says that its identity makes no sense, look there first, and take this note away when it has been seen to work.

## Getting a server

The egg for Pelican does this, in the script inside `pelican/egg-eldoria.yaml`:

| | Sends | Gets |
| --- | --- | --- |
| `POST /v1/servers/bootstrap-install`, once | `token` from `/admin` → **Servrar** → **Install-token**, `platform` (`linux-x64`) | the server's zip with `server-identity.json` and a newly made `server-private.pem` in it |
| `POST /v1/servers/update-download`, at every start | `serverId`, `timestampUnix`, `serverSignature`, `currentTag`, `platform` | `200` with the zip and nothing about who the server is, or `304` when `currentTag` is the newest |

`POST /v1/servers/update-check` takes the same as `update-download`, signed in the same way, and answers `updateAvailable`, `currentTag` and `latestTag`. The egg does without it, since a `304` says the same.

The header `X-GLic-Server-Tag` says which release it was, and that is the next `currentTag`. It was called `X-CivAuth-Server-Tag` in an earlier guide, and the egg understands both. A token is good for an hour unless the administrator says otherwise. It is used up by the answer: whatever else goes wrong after that, the identity and the key have to be put away first. Only when GLic itself could not fetch the server from Git is the token good again.

## The receipt

`sessionReceipt` is `{JSON as Base64Url}.{signature as Base64Url}`, signed by GLic. The JSON has `accountId`, `displayName`, `serverId`, `clientNonce`, `ticketId`, `requiredEntitlement`, `issuedAtUnix` and `expiresAtUnix`. Both the game and the server check the signature, the time, that the server, the number and the product are the right ones, and that it says whose account it is. An access token is written the same way.

## Who the server is

| File in the server's folder | |
| --- | --- |
| `server-identity.json` | `serverId`, `productId` and `authApiUrl`, and `name` if GLic has put it there |
| `server-private.pem` | the private key, as PKCS#8 or SEC1 |

One key is for one running server. Two at different addresses with the same key are refused with `server_key_in_use`, and a server that has moved to another address may have to wait three minutes. A server's id is the only one of its kind in all of GLic, and cannot be moved to another product.

## What the server is called

Nobody has to write the name a second time. The first of these that says something counts:

1. `--name`, which is **Name** in Pelican, and then the setting `name`
2. `name` for this `id` in `GET /v1/servers/official`. The server asks for it after a heartbeat that was answered with `public`, so a new name in GLic is known here within a minute
3. `name` in `server-identity.json`
4. `Eldoria`

GLic's guide has no other way for a server to learn its name. A server on a private network is never in the list, so there the name has to stand in the identity.

## What GLic has besides

None of this is used here. Whoever begins to use some of it moves it up from here, and does as GLic's guide says.

| | |
| --- | --- |
| `POST /v1/auth/resend-verification`, `GET /v1/auth/verify-email` | a new letter to confirm an e-mail address, and the link in it |
| `/v1/account/…` | one's own account: `me`, `profile`, `change-password`, `logout-all`, and to delete it. They are for the launcher and the store |
| `GET /v1/licenses/adventuregame`, `POST /v1/licenses/redeem` | `204` when the account may play, and handing in a `licenseKey`. The launcher does this, and GLic says `missing_license` when a ticket is handed in |
| `/v1/store/…`, `/v1/library/…`, `/v1/launcher/…` | the store, the library with the time played, and the files. They are for the launcher |
| `POST /v1/security/report` | `SecurityReportRequest`. Never about an address on a private network |
| `POST /v1/logs/client`, `POST /v1/logs/server` | `LogSubmissionRequest` and `ServerLogSubmissionRequest`. See below |

**Logs.** GLic keeps a log that is sent to it, and makes an issue of it in the product's repository as well, unless it is only `debug`. This repository is public. So nothing is sent unless the player has been shown it and has said yes to that very log. `userConsented` is `true` only then, and without it GLic answers `400` with `consent_required`. No e-mail addresses, IP addresses, passwords, tokens, tickets or keys may stand in it, nor what other players have written. `level` is `debug`, `info`, `warning`, `error` or `critical`, `title` has room for 200 signs, `message` for 256 KB and `metadataJson` for 8 KB. `sessionId` has to be there, or GLic answers `400` with `session_id_required`: everything with the same one comes in the same issue. `isManualReport` makes an issue of it whatever its `level`. A server signs

```
log|{serverId}|{productId}|{level}|{timestampUnix}|{SHA-256 of message in small hexadecimal digits}|{1 with consent, 0 without}|{accountId, or nothing}
```

## Logged in by the launcher

Whoever has logged in in the launcher need not do it again in the game. When the launcher starts the game it puts two things in its environment:

| | |
| --- | --- |
| `GLIC_AUTH_API_URL`, or `GLIC_AUTH_URL` | where the launcher's GLic is, the same as its `authApiUrl`. It has to be `https`, or `http` on this very computer, and is let be otherwise |
| `GLIC_ACCESS_TOKEN` | an `accessToken` that is as new as can be |

The first is in GLic's guide. **The second is not, and has not been seen to work with the real launcher.** It is what the game understands, and the launcher has to do its part. In C#:

```csharp
// get a new token first, so that it lasts as long as possible
var start = new ProcessStartInfo(exePath) { WorkingDirectory = Path.GetDirectoryName(exePath), UseShellExecute = false };
start.Environment["GLIC_AUTH_API_URL"] = settings.AuthApiUrl;
start.Environment["GLIC_ACCESS_TOKEN"] = session.AccessToken;
Process.Start(start);
```

- **Never** on the command line, where everybody on the computer can read it, and never in a file or a log. The game takes it out of its environment before it does anything else.
- **Never** the `refreshToken`. It is good once, so the launcher would be logged out as soon as the game had used it, or the other way round.
- The token is only used for the GLic whose address came with it. If the game goes to another one, for `ELDORIA_GLIC` comes first, it is let be.
- The gamertag, the account and the time stand in the token itself. Whether it is genuine is for GLic to say, when the game asks for a ticket.
- Whoever the launcher says comes before whoever `login.txt` remembers, and that file is not touched.
- Without a `refreshToken` the game cannot get a new one. Whoever is in the world plays on, since the token is only needed on the way to a server. When GLic does not take it any more, the game goes on with `login.txt` if that is the same account, and otherwise asks one to log in or to start from the launcher again.
- The first line about `login` in the game's `logs/latest.log` says whether the launcher handed something over, and what was wrong with it if it could not be used. The token itself never stands there. **If it says that the launcher handed over nothing, the launcher is not doing its part yet**, and one logs in in the game once.
- Such a token opens the whole account at GLic and not only this game, so a launcher should only give it to programs its owner trusts.

## Where GLic is

The game: `ELDORIA_GLIC` in the environment, then `GLIC_AUTH_API_URL` or `GLIC_AUTH_URL` from the launcher, then `authApiUrl` in the launcher's `launcher-settings.json`, then the address it was built with (`GLIC_URL`), which is `https://glic.natverkstjanst.se`. What the launcher says only counts when it is `https`, or `http` on this very computer. The server: `--glic` or the setting `glic`, then `authApiUrl` in its identity, then the address it was built with.
