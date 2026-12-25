# What is said to GLic

GLic keeps the accounts, the licences, the list of servers and the files the launcher hands out. The game and the server speak to it over HTTPS, in JSON. This is everything they use, as it is in the code: `net/src/glic.rs` has all of it, and `server/examples/glic.rs` answers the same way for tests.

Names of fields are written as here. They are those of the records in `GLic.Shared`, `AuthModels.cs`. Times are whole seconds since 1970. An account's number is a GUID in small letters, with hyphens and without braces.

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
| `GET /v1/servers/official?product=ID` | | `servers`, each with `id`, `name` and `hostHint`. Only those that GLic sees from the internet |
| `POST /v1/tickets` | `serverId`, `clientNonce` (16 to 64 signs, new every time), and `Authorization: Bearer ACCESSTOKEN` | `ticket` |

A `401` to a ticket means that the access token is too old: get a new one and try once more. A `400`, `401` or `403` to a refresh means that one has to log in again. Anything else, or no answer at all, is no reason to forget who is logged in.

## What the server asks

The server signs with ES256 (ECDSA on P-256 with SHA-256) and the key in `server-private.pem`. A signature is the 64 bytes of r and s, written as Base64Url without `=`. What is signed is the text in UTF-8, letter for letter:

```
redeem:     {serverId}|{ticket}|{clientNonce}|{requiredEntitlement}|{timestampUnix}
heartbeat:  heartbeat|{serverId}|{timestampUnix}|{accountIds with a comma between them}
update:     update-download|{serverId}|{timestampUnix}|{currentTag}
```

| | Sends | Gets |
| --- | --- | --- |
| `POST /v1/tickets/redeem` | `ticket`, `serverId`, `clientNonce`, `requiredEntitlement`, `timestampUnix`, `serverSignature` | `allowed`, `accountId`, `displayName`, `entitlements`, `sessionReceipt`, or `errorCode` and `message` |
| `POST /v1/servers/heartbeat`, every minute | `serverId`, `timestampUnix`, `serverSignature`, `accountIds`, `gamePort`, and `hostHint` when the setting `host` says something | `ok`, `licensedAccounts`, `exposure`, or `errorCode` and `message` |

`requiredEntitlement` is the product's id, `eldoria`. The list in a heartbeat is sent even when nobody is there, and the signed text then ends with `|`. In an update both `currentTag` and the `|` before it are left out when there is no server yet. `gamePort` and `hostHint` are not signed. The server's clock may be two minutes wrong at most.

`exposure` is `public`, `public_unreachable` (GLic did not get through to `gamePort`), `local` or `unknown`. The server writes in its log when it changes.

**Codes:** `server_revoked`, `clock_skew`, `invalid_server_signature`, `server_key_in_use`, `invalid_ticket`, `ticket_mismatch`, `ticket_used`, `account_banned`, `email_not_verified`, `missing_license`. What they mean to a player stands in `explain()` in `net/src/glic.rs`.

**Two things have not been seen in GLic's own code**, only in its guide: that `serverSignature` is written as Base64Url, and what the fields in `server-identity.json` are called. If GLic answers `invalid_server_signature`, or the server says that its identity makes no sense, look there first, and take this note away when it has been seen to work.

## Getting a server

The egg for Pelican does this, in the script inside `pelican/egg-eldoria.yaml`:

| | Sends | Gets |
| --- | --- | --- |
| `POST /v1/servers/bootstrap-install`, once | `token` from `/admin` → **Servrar** → **Install-token**, `platform` (`linux-x64`) | the server's zip with `server-identity.json` and a newly made `server-private.pem` in it |
| `POST /v1/servers/update-download`, at every start | `serverId`, `timestampUnix`, `serverSignature`, `currentTag`, `platform` | `200` with the zip and nothing about who the server is, or `304` when `currentTag` is the newest |

The header `X-CivAuth-Server-Tag` says which release it was, and that is the next `currentTag`. A token is used up by the answer: whatever else goes wrong after that, the identity and the key have to be put away first.

## The receipt

`sessionReceipt` is `{JSON as Base64Url}.{signature as Base64Url}`, signed by GLic. The JSON has `accountId`, `displayName`, `serverId`, `clientNonce`, `ticketId`, `requiredEntitlement`, `issuedAtUnix` and `expiresAtUnix`. Both the game and the server check the signature, the time, and that the server, the number and the product are the right ones. An access token is written the same way.

## Who the server is

| File in the server's folder | |
| --- | --- |
| `server-identity.json` | `serverId`, `productId` and `authApiUrl` |
| `server-private.pem` | the private key, as PKCS#8 or SEC1 |

One key is for one running server. Two at different addresses with the same key are refused with `server_key_in_use`.

## Where GLic is

The game: `ELDORIA_GLIC` in the environment, then `authApiUrl` in the launcher's `launcher-settings.json`, then the address it was built with (`GLIC_URL`). The server: `--glic` or the setting `glic`, then `authApiUrl` in its identity, then the address it was built with.
