# Character Design Plan

## 1. Mål
Omarbeta karaktärssystemets visuella tillgångar från grunden i Blender. Prioritera naturlig anatomi, trovärdiga rörelser, anpassningsmöjligheter och god spelprestanda. Planen kompletterar GAME_PLAN.md.

## 2. Grundmodeller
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
