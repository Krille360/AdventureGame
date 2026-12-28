# Character Design Plan

## 1. Mål
Omarbeta karaktärssystemets visuella tillgångar från grunden i Blender. Prioritera naturlig anatomi, trovärdiga rörelser, anpassningsmöjligheter och god spelprestanda. Planen kompletterar GAME_PLAN.md.

## 2. Grundmodeller
- Ge båda kroppstyperna egna reglage för bröstkorgens bredd, midjebredd, höftbredd, lårbredd och underbenens bredd. Håll bröstvolym skild från bröstkorgens bredd. Kontrollera övergångarna kring armhålor, bäcken, knän och anklar vid kombinerade ändringar.
- Bygg om manliga och kvinnliga kroppar med naturliga proportioner, mjuka konturer och bättre topologi. Undvik kantiga partier även utan skuggor.
- Ge magmuskler, navel och näsa naturligt tredimensionellt djup. Förbättra händer, fötter, fingrar, tår, naglar och leder.
- För vuxna karaktärer: utforma anatomiskt trovärdiga bröstvårtor och könsorgan, med naturliga pigmentvariationer utifrån hudton, tydliga anatomiska former och justerbar storlek för manliga könsorgan. Kläder ska följa kroppens former naturligt.
- Undvik överexponerade ljusa hudtoner; bevara hudstruktur och ansiktsdetaljer.

## 3. Riggning och kroppsfysik
- Förbättra skelett, skinning och viktning. Åtgärda särskilt onaturlig deformation av kvinnors bröst när en bågskytt sträcker ut armen.
- Implementera naturliga sekundära rörelser för bröst, säte och relevant mjukvävnad vid gång och löpning, även utan kläder. Vuxna manliga könsorgan ska ha lämplig separat fysik.
- Anpassa fysiken efter kroppstyp och klädsel; undvik instabilitet, överdrivna rörelser och genomträngning.

## 4. Kläder
Designa om samtliga kläder från grunden i Blender. Säkerställ naturlig passform över olika kroppstyper, anatomiska konturer, trovärdig deformation och minimalt clipping under animationer.


### Individuella klädesplagg och kategorier
- Varje klädesplagg ska vara en separat, individuellt valbar tillgång, inte ett färdigt paket med flera plagg.
- Tops ska endast innehålla överdelar. Byxor, västar, rockar/robes och andra plagg ska separeras och placeras i relevanta kategorier eller lager.
- En robe som idag innehåller väst och byxor ska delas upp så att dessa kan väljas och bytas oberoende av varandra.
- Stöd naturlig kombination och lagerhantering mellan kompatibla plagg. Kontrollera passform, clipping och animationer. Eventuella konflikter mellan lager ska hanteras tydligt.
- Exakt kategoriindelning och lagerregler fastställs vid implementationen.

## 5. Hår och skägg
Designa om samtliga frisyrer och skägg från grunden. Hår som faller från bakhuvudet över axlarna och ned på framsidan ska ha naturliga böjningar och sammanhängande hårflöde. Skägg ska ansluta naturligt till ansiktet. Stöd justerbar lugghöjd där frisyren tillåter det.

## 6. Character Designer
- Ge mun och läppar tydligare djup, konturer och volym med justerbar läppfyllighet.
- Gör näsans vertikala placering justerbar oberoende av form och storlek.
- Säkerställ att utseendeinställningar fungerar tillsammans utan onaturliga deformationer.
- Optimera förhandsvisning och resursinläsning så att ändringar visas snabbt.

## 7. Kvalitetskontroll och prestanda
Testa modeller från alla vinklar, i olika ljusförhållanden inklusive utan skuggor, med varierande hudtoner, kroppstyper, kläder och animationer. Testa särskilt bågskytte, gång och löpning. Profilera CPU/GPU, bildtider och kostnaden för fysik och rendering. Använd lämpliga detaljnivåer och välj teknisk implementation efter mätning.

## 8. Föreslagen arbetsordning
Grundmodeller och topologi, därefter riggning och deformation, ansikts- och kroppsanpassning, kläder, hår och skägg, kroppsfysik samt integration och tester. Exakta tekniska lösningar och justeringsintervall beslutas vid implementationen.

## 9. Omdesign av Character Designer-menyn
- Anpassa menyernas visuella stil till övriga spelets gränssnitt: typografi, färger, knappar, paneler, reglage och navigering.
- Organisera menyvalen i logiska kategorier, exempelvis kropp, ansikte, hud, hår och skägg. Gruppera relaterade inställningar och ge dem tydliga namn.
- Gör justeringarna intuitiva och konsekventa, med tydliga reglage, begripliga värden och direkt visuell återkoppling. Överväg återställning per inställning och kategori.
- Ge karaktärens förhandsvisning tillräckligt utrymme och undvik att menyer skymmer relevanta kroppsdelar. Gör det enkelt att växla mellan helkropps- och ansiktsvy.
- Bevara befintliga anpassningsmöjligheter och ge nya inställningar en naturlig plats. Säkerställ att layouten fungerar vid olika upplösningar och fönsterstorlekar.
- Utvärdera navigation, responsivitet och användbarhet. Exakt layout och kategoriordning beslutas vid implementationen.

## 10. Kroppslängd och särdrag för olika folk
- Vanliga vuxenlängder för människor är 168–188 cm för män och 158–175 cm för kvinnor. Behåll möjligheten att välja ovanligt korta och långa figurer. Mät från marken till hjässan utan hår, öron eller horn.
- Skilj på människors rundade öron, alvers långa spetsar, dvärgars bredare öron, demoners utåtriktade öron och beastfolks djuröron. Kontrollera fästet både med hår och med rakad hjässa. Beastfolk ska ha ett enda par öron.
- Anpassa svansens rot, längd, böjning, päls och rörelse efter djurslag. Kontrollera att svansen följer bäckenet utan att skära genom plagg eller ben.
- Demonernas horn ska växa naturligt ur huvudet. Vingarna ska fästa vid skulderbladen. Kontrollera hår runt hornfästena samt hur vingarna möter axlar, rygg och kläder vid rörelse.
- Testa alla fem folk med flera kroppslängder och ansiktsformer. De båda Blender-prototyperna och deras nuvarande begränsningar beskrivs i [Scout](art/README.md).

## 11. Hår, vind och plaggvarianter

- Jämför båda vuxna grundfigurerna med spelmodellerna före Blender-arbetet (commit `199c5ba`) i samma kamera, ljus, klädsel och rörelse. Granska särskilt profil, tyngdöverföring, andning och hur håret följer axlarna. Prova människor, alver, beastfolk, orcher, demoner och dvärgar samt gobliner i testläget. Behåll referensbilder innan modellen byts ut. Ersätt spelmodellerna först när både män och kvinnor tydligt överträffar referensen i alla spelbara folk.
- Bygg frisyrer och skägg från förankrade rötter, med individuella längder, riktningar och mjuka böjar. Låt styva partier, flätor och lösa hårtoppar reagera olika. På högsta detaljnivå ska enskilda hårstrån kunna röra sig självständigt. Mät kostnaden för närbild och folksamling separat.
- Samma vindfält ska styra hår, skägg och tyg. Kontrollera vindstilla, svag vind, byar, storm och riktningsbyte under gång och löpning. Kontrollera sömmar och fästen, särskilt vid hals, axlar och midja. Jämför OpenGL och Vulkan med skuggor på och av.
- Välj färdiga plaggvarianter med färgade miniatyrer direkt vid plagget. Mantlar och halsdukar ska ha egna kort och kunna bytas oberoende. Behåll gamla sparade färger tills spelaren väljer nytt. Lägg till matchande underkläder med skira partier i flera färger som även går att bära separat.

## 12. Passform, vapen och musknappar

- Kontrollera alla sex spelbara folk och gobliner i testläget på båda kroppstyperna och vid olika kroppslängder. Granska hudens konturer och färg i närbild. Kontrollera att täckande plagg följer en slät kroppsyta och att övergången till synlig hud saknar hål.
- Visa kvinnospecifika, mansspecifika och gemensamma snitt för överdelar, underdelar och skor. Gruppera frisyrerna på samma sätt. Skägg hör till män. Bevara sparade nummer när nya alternativ läggs till.
- Testa lång mantel med vida ärmar, långt hår, halsduk, kjol och vapen vid gång, löpning, vändningar och vindbyar. Kontrollera även att byxor sitter innanför stövelskaften.
- Fäst baljor i bältet och låt ryggremmar följa bröstkorgen. Händer, kollisionsvolymer och ritade vapen ska använda samma fästpunkter. Heavy Knight bär sköld och ett svärd som är ungefär 26 procent längre än en lika lång Swordsman har. Smeden behåller hammaren.
- Vänster och höger musknapp är som standard primär och sekundär utrustningshandling för varje klass. Gåvor och inlärda färdigheter använder andra platser. Jägaren har båge och kniv från början. Triple Shot kan fortfarande vara en startgåva eller läras in senare. Den får aldrig ersätta kniven.

## 13. Öron, sömnad och karaktärsmeny

- Välj folk och hudton först, därefter ansikte och hår, klass och sist klädsel. Behåll tidigare hudtoner när en figur läses in. Låt spelaren ta av och på varje underplagg separat.
- Kontrollera både öronstorlek och öronlängd för människor, alver, orcher, dvärgar, demoner och alla varianter av beastfolk. Granska även gobliner. Öronen ska sitta kvar vid tinningen eller uppe på huvudet när huvudets bredd och höjd ändras.
- [Blenderbiblioteken](art/README.md) innehåller öron och plagg. Spelet använder öronens geometri direkt. Kläderna har separata Blenderformer för passform, snitt och ytdekoration. Spelet anpassar lagren efter kroppen och låser sömmarna i tygsimuleringen. Rusts grundsnitt används för passform och för att bygga om nät som behöver andra öppningar eller inte kan projiceras säkert.
- Prova även uniformerna på stadsbor, vakter, rövare och humanoida demoner i grottor. Granska hur plaggen möter hår, svans, vingar, vapenremmar och mantel i rörelse.
