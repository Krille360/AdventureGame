# What is said to GLic

GLic keeps the accounts, the licences, the list of servers and the files the launcher hands out. The game and the server speak to it over HTTPS, in JSON. This is everything they use, as it is in the code: `net/src/glic.rs` has all of it, and `server/examples/glic.rs` answers the same way for tests.

It is written after GLic's own guide, *Utveckla produkter med GLic*, and the records in `GLic.Shared`, `AuthModels.cs`, as both were on 25 December 2026. GLic goes by them and not by this page: when the owner has newer ones, this page is what changes. GLic itself stands on a private network and cannot be tried from anywhere else yet.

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
| `GET /v1/servers/official?product=ID` | | `servers`, each with `id`, `name` and `hostHint`, and with `productId`, `isOfficial`, `isPublic`, `exposure`, `gamePort`, `portReachable` and `lastHeartbeatAt`, which the game does not need. Only official ones that GLic sees from the internet. Asked without logging in |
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
| `POST /v1/servers/heartbeat`, every minute | `serverId`, `timestampUnix`, `serverSignature`, `accountIds`, `gamePort`, and `hostHint` when the setting `host` says something | `ok`, `licensedAccounts`, `exposure`, `isPublic`, `portReachable`, `activeIp`, or `errorCode` and `message` |

`requiredEntitlement` is the product's id, `eldoria`. The list in a heartbeat is sent even when nobody is there, and the signed text then ends with `|`. In an update both `currentTag` and the `|` before it are left out when there is no server yet. `gamePort` (1 to 65535), `hostHint` (255 signs at most) and `platform` are not signed. The server's clock may be two minutes wrong at most.

`exposure` is `public`, `public_unreachable` (GLic did not get through to `gamePort`, which it tries every five minutes at most), `local` (the server came from a private address: `10.…`, `192.168.…`, `172.16.…` to `172.31.…`, `100.64.…` to `100.127.…`, `.local` and the like) or `unknown`. The server writes in its log when it changes.

**Codes:** `server_revoked`, `clock_skew`, `invalid_server_signature`, `server_key_in_use`, `invalid_ticket`, `ticket_mismatch`, `ticket_used`, `account_banned`, `email_not_verified`, `missing_license`. What they mean to a player stands in `explain()` in `net/src/glic.rs`.

**Two things stand neither in GLic's guide nor in `AuthModels.cs`**, and are what is most likely: that `serverSignature` is written as Base64Url, the way tokens are, and what the fields in `server-identity.json` are called, `name` among them, if it is there at all. If GLic answers `invalid_server_signature`, or the server says that its identity makes no sense, look there first, and take this note away when it has been seen to work.

## Getting a server

The egg for Pelican does this, in the script inside `pelican/egg-eldoria.yaml`:

| | Sends | Gets |
| --- | --- | --- |
| `POST /v1/servers/bootstrap-install`, once | `token` from `/admin` → **Servrar** → **Install-token**, `platform` (`linux-x64`) | the server's zip with `server-identity.json` and a newly made `server-private.pem` in it |
| `POST /v1/servers/update-download`, at every start | `serverId`, `timestampUnix`, `serverSignature`, `currentTag`, `platform` | `200` with the zip and nothing about who the server is, or `304` when `currentTag` is the newest |

`POST /v1/servers/update-check` takes the same as `update-download`, signed in the same way, and answers `updateAvailable`, `currentTag` and `latestTag`. The egg does without it, since a `304` says the same.

The header `X-CivAuth-Server-Tag` says which release it was, and that is the next `currentTag`. A token is good for an hour unless the administrator says otherwise. It is used up by the answer: whatever else goes wrong after that, the identity and the key have to be put away first. Only when GLic itself could not fetch the server from Git is the token good again.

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
| `GET /v1/licenses/eldoria`, `POST /v1/licenses/redeem` | `204` when the account may play, and handing in a `licenseKey`. The launcher does this, and GLic says `missing_license` when a ticket is handed in |
| `/v1/store/…`, `/v1/library/…`, `/v1/launcher/…` | the store, the library with the time played, and the files. They are for the launcher |
| `POST /v1/security/report` | `SecurityReportRequest`. Never about an address on a private network |
| `POST /v1/logs/client`, `POST /v1/logs/server` | `LogSubmissionRequest` and `ServerLogSubmissionRequest`. See below |

**Logs.** GLic does not keep a log that is sent to it: it makes an issue of it in the product's repository, and this repository is public. So nothing is sent unless the player has been shown it and has said yes to that very log. `userConsented` is `true` only then, and without it GLic answers `400` with `consent_required`. No e-mail addresses, IP addresses, passwords, tokens, tickets or keys may stand in it, nor what other players have written. `level` is `debug`, `info`, `warning`, `error` or `critical`, `title` has room for 200 signs, `message` for 256 KB and `metadataJson` for 8 KB. A server signs

```
log|{serverId}|{productId}|{level}|{timestampUnix}|{SHA-256 of message in small hexadecimal digits}|{1 with consent, 0 without}
```

## Where GLic is

The game: `ELDORIA_GLIC` in the environment, then `authApiUrl` in the launcher's `launcher-settings.json`, then the address it was built with (`GLIC_URL`). The server: `--glic` or the setting `glic`, then `authApiUrl` in its identity, then the address it was built with.
