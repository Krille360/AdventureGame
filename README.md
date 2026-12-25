<p align="center">
  <img src="assets/eldoria.webp" alt="Eldoria" width="280">
</p>

# AdventureGame – Eldoria 2.3

Ett svenskt äventyrsrollspel i 3D med Three.js, fyra yrken, gillesuppdrag och samspel.

[Spela Eldoria](https://rang-noll-eldoria-7k2.leafybaron5.chatgpt.site/spela-23)

## Kör lokalt

För enbart klienten, kör `python3 -m http.server 8000 --directory client` och öppna http://localhost:8000. Onlinetjänsterna behöver servern.

För hela spelet med Node.js och Cloudflare Wrangler, kör följande från projektroten.

```sh
node build.mjs
npx wrangler d1 migrations apply DB --local
npx wrangler dev
```

Bygget paketerar klienten i `dist/server/index.js`. För en egen driftsättning behöver du skapa en D1-databas, ange databasens ID i `wrangler.jsonc` och tillämpa migreringarna på den databasen.

## Kontroller

WASD för rörelse, mus för kameran, mellanslag för dubbelhopp och Skift för vindsteg. Tryck I för Stats och yrkesval, J för uppdrag, G för gillet, B för ryggsäck, E för interaktion, P för grupp och Tab för spelarlistan. Z, X och C aktiverar yrkets förmågor.

Sparfiler lagras i webbläsaren. I en grupp sparas framstegen hos ledaren.

Three.js distribueras med sin [MIT-licens](client/THREE-LICENSE.txt).
