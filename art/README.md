# Scout i Blender och Eldoria

Scout.blend och ScoutFemale.blend är två vuxna grundfigurer för fem folk.
De används i klientens fotoläge `--lab`. Spelet lägger på hår och målar ansiktet.
Byxor och stövlar ingår i Body, liksom linnet på ScoutFemale. Tunic och Belt
är separata objekt. Dölj båda för att se basplaggen.

[Kvinnlig grundform från tre vinklar](../docs/scout-profile.jpg) · [Grundformer](../docs/scout-duo.jpg) · [Löpning](../docs/scout-runner.jpg) · [Bågskytte](../docs/scout-aim.jpg) · [Bredare höfter och smalare midja](../docs/scout-curves.jpg) · [Smalare ben och bröstkorg](../docs/scout-slim.jpg)

I den vanliga karaktärsskaparen finns samma fem breddmått under **Body → Proportions**.
[Den kvinnliga](../docs/scout-fpanel.jpg) och [den manliga](../docs/scout-mpanel.jpg)
förhandsvisningen använder spelets procedurgenererade kroppar.
[Spelmodellen i basplagg](../docs/character-profile.jpg) visas med samma
kameravinklar som Scout. Kontrollera passformen på båda modellerna. De äldre detaljbilderna nedan visar
den första manliga prototypen.

[Ansikte vid 0](../docs/scout-face-min.jpg) · [Ansikte vid 1](../docs/scout-face-max.jpg) · [Hand](../docs/scout-hand.jpg) · [Överkropp](../docs/scout-torso.jpg)

## Folk och kroppslängd

| Folk | Val i testläget | Öron i Blender |
| --- | --- | --- |
| [Människa](../docs/scout-human.jpg) | `race=0` | Basis |
| [Alv](../docs/scout-elf.jpg) | `race=1` | Elf |
| [Demon](../docs/scout-demon.jpg) | `race=4 horns=.65 wings=.85` | Demon |
| [Beastfolk](../docs/scout-beast.jpg) | `race=5 kin=3` | Beast |
| [Dvärg](../docs/scout-dwarf.jpg) | `race=6` | Dwarf |

Visa en öronform åt gången med värdet 1 och övriga 0. Beast slätar ut
tinningarna. Spelet lägger till djuröron och svans efter valet av `kin`.
1 är katt, 2 varg, 3 räv, 4 hare, 5 björn och 6 lejon. Horn och vingar
byggs också i spelet. Dvärgens kortare ben och bredare axlar följer
spelets skelett vid inläsning.

[Hammargrepp](../docs/scout-grip.jpg) · [Rävsvans i rörelse](../docs/scout-tail.jpg) · [Vingar](../docs/scout-wings.jpg)

Längdreglaget `tall` går från 0 till 1. För människor, alver, demoner
och beastfolk motsvarar 0,25–0,75 längder på 168–188 cm för män och
158–175 cm för kvinnor. Dvärgar har en egen kortare skala. Längden
mäts till hjässan. Karaktärsskaparen och vanliga spelfigurer använder
samma beräkning. Sparade reglagevärden får därmed nya centimeterangivelser.

## Redigera grundkroppen

Båda filerna innehåller också **Anatomy**, en separat vuxen grundkropp i
spelets stil. Den är dold från början så att den inte överlappar Body.
Dölj Body, Tunic och Belt i Outliner. Visa sedan Anatomy med ögonikonen.
Objektet har samma skelett som Body, egna breddreglage och hudfärg i Dye.
Välj Solid och Color → Attribute för att granska färgerna.

På Anatomy styr Muscle hur tydligt magmusklerna och ryggmusklerna framträder.
Muscle går från 0 till 1. Chest och Seat går från −1 till 1 med grundformen
vid 0. De ändrar bröstets respektive sätets profil oberoende av bröstkorgens
och höfternas bredd. Dessa reglage på Anatomy påverkar enbart Blender.
Kontrollera rigg, hudvikter, topologi och de 256 kombinationerna av ytterlägen
med följande kommandon från repots rot.

```sh
blender -b art/Scout.blend --python-exit-code 1 -P tools/check_scout.py
blender -b art/ScoutFemale.blend --python-exit-code 1 -P tools/check_scout.py
```

Anatomy har ett sammanhängande triangulerat nät. Ansiktet saknar spelets
målade detaljer. Denna kropp är ett underlag för vidare modellering och
passning av plagg. Exportören läser fortfarande Body, Tunic och Belt.
Ändringar på Anatomy överförs inte automatiskt till Body eller till
karaktärsskaparen.

## Ändra modellen

Öppna valfri grundfigur i Blender 5.3. Välj Body och öppna Object Data Properties
(grön triangel). Under Shape Keys går Chest och Arms från 0 till 1.
Tunic och Belt följer Body genom drivers. Eldoria är skelettet i Outliner.

| Mått | Shape Key | Testläge |
| --- | --- | --- |
| Bröstkorg | Ribcage | `ribcage` |
| Midja | Waist | `waist` |
| Höfter | Hips | `hips` |
| Lår | Thigh | `thigh` |
| Underben | Calf | `calf` |

De fem bredderna går från −1 till 1 i Blender och 0 till 1 i spelet.
Grundformen motsvarar 0 i Blender och 0,5 i spelet. Chest styr volym separat.
Behåll förskjutningarna för Ribcage, Hips, Thigh och Calf längs X-axeln.

På Body styr Jaw käkbredden, Lips läpparnas volym och NoseHeight näsans
höjd. Alla går från 0 till 1. Näshöjd börjar på 0,5 och övriga på 0.
Lips påverkar även färgen på läpparna i spelmotorn.

Exporten läser basformen och tio formreglage samt fyra öronvarianter oberoende av
reglagens förhandsvärden. Behåll objektnamn, benens slot och vilopositioner.
Arbeta på grundgeometrin. Exportören tillämpar inga modifierare.
Dye anger färg per hörn, Surface och Part styr material och konturer,
Face anger koordinater för spelets ansiktsmålning. Covered på Body markerar
ytor under tunikan. Spelet utelämnar en triangel när alla tre hörnen är
markerade och tunikan används. Uppdatera markeringen om plaggets snitt ändras.

## Exportera och testa från repots rot

Spara i Blender först. Varje export ersätter motsvarande .eld-fil.

```sh
blender -b art/Scout.blend --python-exit-code 1 -P tools/export_scout.py
blender -b art/ScoutFemale.blend --python-exit-code 1 -P tools/export_scout.py
cargo run -p eldoria -- --lab character.ppm wear=2 underwear=1 top=255 bottom=255 legs=0 shoes=0 yaw=0,1.57,2.7 gap=.65 fov=.27 centre=1.1
cargo run -p eldoria -- --lab profile.ppm scout=art/ScoutFemale.eld tunic=0 yaw=0,1.57,2.7 gap=.65 fov=.27 centre=1.1
cargo run -p eldoria -- --lab pair.ppm scout=pair yaw=0 gap=.93 fov=.337 ribcage=.85 waist=.16 hips=.86 thigh=.74 calf=.61
cargo run -p eldoria -- --lab draw.ppm scout=pair clip=draw yaw=-.86 gap=1.38 fov=.36 chest=1 waist=.15 ribcage=1 arms=1
cargo run -p eldoria -- --lab female.ppm scout=art/ScoutFemale.eld belt=0
cargo test -p eldoria --lib actors::scout
cargo run -p eldoria -- --lab idle.ppm scout=art/Scout.eld fov=0.363 gap=.84
cargo run -p eldoria -- --lab run.ppm scout=art/Scout.eld fov=0.363 gap=.84 chest=1 waist=1 arms=1 speed=4
cargo run -p eldoria -- --lab base.ppm scout=art/Scout.eld fov=0.363 gap=.84 tunic=0
cargo run -p eldoria -- --lab face.ppm scout=art/Scout.eld view=face yaw=0,.8,1.57 gap=.24 fov=.135 lips=1 jaw=1 nose_y=1
cargo run -p eldoria -- --lab hand.ppm scout=art/Scout.eld view=hand yaw=0 fov=.22
cargo run -p eldoria -- --lab torso.ppm scout=art/Scout.eld view=torso yaw=0,.85 gap=.51 fov=.172 tunic=0
cargo run -p eldoria -- --lab grip.ppm scout=art/Scout.eld view=grip prop=hand.hammer angle=1 fov=.21
cargo run -p eldoria -- --lab fox.ppm scout=art/Scout.eld race=5 kin=3 yaw=.3,1.57,2.65 speed=2 gap=.87 fov=.39 centre=.97
cargo run -p eldoria -- --lab demon.ppm scout=art/Scout.eld race=4 yaw=.35,1.57,2.85 gap=1.21 fov=.41 centre=1.01
```

ELD5 är ett försöksformat för tre meshobjekt och spelets 27 fasta ben.
Koordinaterna lagras i meter med Y uppåt. Varje hörn har högst fyra vikter.
Klienten blandar formskillnaderna en gång vid inläsning och räknar om
normalerna före animation. Endast testläget använder filen. Karaktärsskaparen sparar
de nya värdena sist på raden `tailoring`. Äldre rader får 0,5 för saknade mått.

## Spelmodeller, garderob och vind

[Jämför spelmodellerna](../docs/character-comparison.jpg) från `199c5ba`
till vänster med de uppdaterade till höger. Uppifrån syns människa, alv,
orch, goblin, demon, beastfolk och dvärg. Goblin finns bara i testläget
av dessa sju. Kameran är låst så att även ändringarna av kroppslängd syns.

[Provrummet](../docs/character-wardrobe.jpg) visar plaggens färgvarianter.
Under **Wardrobe** väljer du plagg och klickar på en av miniatyrerna.
Enkla symboler visar färgerna medan spelet förbereder bilderna.
Använd **Capes** och **Scarves** för att prova eller ta av ytterplaggen.
Prova **Still**, **Breeze**, **Wind** och **Storm** i stående, gång och löpning.

Se [hår och kläder i blåst](../docs/character-wind.jpg). I grafikmenyn styr **Hair & beard wind** hur hårstrån följer vindbyarna.
Lägsta läget behåller rörelsen i hårets styrkurvor. Nästa nivå böjer
stråna längs vinden. De två högsta varierar rörelsen mellan hårslingor
och lägger till snabbare rörelser i topparna. Det är en blandning av
styrkurvor och animerade hårstrån. Kollisionsberäkningen använder
styrkurvorna. Kjolar, mantlar och halsdukar har tygsimulering som
reagerar starkare vid fria kanter. Åtsittande plagg följer kroppen.

Exempel från repots rot med den vanliga klienten och samma reglage
som i provrummet finns nedan. I fotoläget anges vindstyrkan direkt.

```sh
cargo run --release -p eldoria -- --lab wind.ppm sex=fm hair=23 beard=11 top=39 bottom=11 cape=2 scarf=1 wind=18 hairwind=3 yaw=.5,2.4 gap=.9 fov=.39 fine=1.35
cargo run --release -p eldoria -- --lab styles.ppm sex=fm hair=23,24 top=39,40 bottom=11 yaw=.4 gap=.79 fov=.36 wind=12 fine=1.35
cargo run --release -p eldoria -- --lab beard.ppm sex=m hair=24,23 beard=11,12 view=face yaw=.4 gap=.44 fov=.2 wind=15
```

## Öron och kläder i spelet

Ears.blend innehåller tolv öronmodeller. Redigera den ena sidan och behåll
objektnamnen. Spelet speglar örat, placerar det på huvudet och anpassar
storlek och längd. I fotoläget styrs dessa med `ears` och `ear_length`
från 0 till 1 med 0,5 som mittvärde.

Wardrobe.blend innehåller 123 modeller sorterade efter plaggtyp och sparat
nummer. Välj ett objekt och redigera formnyckeln Design i förhållande till
Fit. Förskjutningar ut från kroppen ger relief och lodräta förskjutningar
styr fållen. Måla Braid för broderi och Inset för skuggning. Egenskapen
accent anger trådens färg. Attributen Around och Height placerar detaljerna
på spelets kroppsanpassade snitt. Båda sidorna delar mönster. Flera lager
i en uniform delar samma mönster.

Ändra silhuetten i formnyckeln Cut. Fit är referensformen. Behåll
attributet Piece och dess numrering för att hålla isär plaggens lager.
Ändra inte ordningen på punkterna i hängande tyg. Den första raden utgör
sömmen mot kroppen. På hatten löper raderna från brättet till spetsen.
Exporten skriver både `wardrobe.mesh` för mönstren och `cuts.mesh` för
geometrin. Spelet läser de båda filerna.

Spelet passar in Blendernätet efter karaktärens kroppsdelar och kontrollerar
hur trianglarna förändras vid projektionen. Vid stora avvikelser, andra
öppningar, tunna kanter eller extra delar bygger spelet ett kroppsanpassat
nät och överför Cut från Blenderlagret. Grundsnitten i Rust behövs därför
fortfarande. För hängande tyg överförs Cut till tygsimuleringens viloläge
med fästena kvar. Hattens form skalas efter huvudet.

Spara i Blender och exportera från projektets rot med Blender 5.3.

```sh
blender -b -noaudio art/Ears.blend --python-exit-code 1 -P tools/ears.py
blender -b -noaudio art/Wardrobe.blend --python-exit-code 1 -P tools/wardrobe.py
cargo test -p eldoria --lib actors::
```

Versionshantera både källfilen och motsvarande .mesh. Exporten ovan behåller
redigeringar. Följande kommandon bygger däremot om Blenderfilerna från grunden
och skriver över manuella ändringar. Använd dem bara vid en avsiktlig ombyggnad.

```sh
export ELDORIA_LININGS="$(mktemp -d)"
cargo test -p eldoria --lib export_linings -- --ignored
blender -b -noaudio --factory-startup --python-exit-code 1 -P tools/wardrobe.py -- --build "$ELDORIA_LININGS"
blender -b -noaudio --factory-startup --python-exit-code 1 -P tools/ears.py -- --build
```

## Städer, träd och grottportar

Öppna `Realms.blend` för att granska de exporterade modellerna i meter.
`leaf_vault` används på alvernas hus, `copper_hall` i Khazrun och
`tusk_frame` tillsammans med `pavilion` i Cinderhollow. `vault_gate`
ramar in den översta trappan. `heartwood` och `moon_leaves` delar en
lokal nollpunkt 18 meter över marken.

Ändra modellerna i `tools/architecture.py` och `tools/sylvanor.py`.
Följande kommando bygger om både Blender-projektet och spelmesherna.
Spara manuella Blender-ändringar i en separat kopia innan du kör det.

```sh
blender -b -noaudio --factory-startup --python-exit-code 1 -P tools/frontier.py -- art/Realms.blend
```
