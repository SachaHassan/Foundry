# Foundry

Jeu d'usine façon Factorio, en Rust + [macroquad](https://macroquad.rs), rendu **2D isométrique**.

    cargo run --release

Sous Linux : `libx11-dev libxi-dev libgl1-mesa-dev libasound2-dev`.
Un workflow GitHub Actions (`.github/workflows/build.yml`) compile des exécutables Windows/Linux/Mac.

## Jouer

Vous êtes un ouvrier (bonhomme orange) : vous vous déplacez, minez à la main et construisez
avec les ressources de votre sac. Plus de mode dieu.

| Action | Contrôle |
|---|---|
| Se déplacer | Une touche = une direction à l'écran : Z haut, S bas, Q gauche, D droite (deux touches = diagonale). WASD et flèches aussi |
| Zoom | Molette |
| Miner à la main | Rien de sélectionné + clic gauche maintenu sur un gisement |
| Onglet de construction | Tab ou clic sur les onglets (Logistique, Production, Énergie, Installations) |
| Choisir un bâtiment | 1-7 (de l'onglet courant) ou clic sur la barre (re-cliquer / X = désélectionner) |
| Construire | Clic gauche (maintenir pour peindre) — consomme le coût affiché |
| Pivoter | R (sur un bâtiment déjà posé : le re-poser dans une autre direction) |
| Démonter | Clic droit (coût remboursé, contenu récupéré) |
| Ouvrir un bâtiment | Clic gauche (rien de sélectionné) ou Maj + clic gauche |
| Inventaire + fabrication manuelle | E |
| Recherche | T |
| Livre de craft | B |
| Carte | M |
| Pause / menu | Échap |

Portée limitée (cercle blanc) : approchez-vous pour construire, miner ou démonter.

## Progression suggérée

1. Minez fer, cuivre, pierre, charbon à la main. Fabriquez des engrenages (E).
2. Foreuse sur un gisement -> convoyeur -> fonderie (5 pierres) -> coffre.
3. Réglez le coffre (clic) : "Sortie vers l'avant" + filtre pour l'alimenter vers une machine.
4. Assembleur (réglé sur Pack rouge) + Laboratoire, puis choisissez une recherche (T).
5. Débloquez : routeur, pont, trieur, convoyeur rapide, acier, science bleue, améliorations...
6. Objectif final : "Programme spatial".

## Architecture

    src/
      main.rs          fenêtre + boucle
      game.rs          entrées, événements UI, simulation à pas fixe, rendu
      config.rs        constantes d'équilibrage
      item.rs          Item + Inventory
      recipes.rs       recettes (données)
      research/        arbre techno (tech.rs, données), Rules (effets), Research (état)
      player.rs        joueur : déplacement, sac, minage manuel
      world/           terrain procédural (gisements finis) + grille + transferts
      building/        trait Building + 1 fichier par famille (belt, logistics, crafter, chest, lab, miner)
        inspect.rs     Inspect/Action : contrat entre bâtiments et fenêtre d'inspection
      ui/              hud, fenêtres, widgets : lit l'état, renvoie des UiEvent
      viewport.rs, gfx.rs, render.rs   caméra et dessin

## Étendre

- Nouvelle technologie : une entrée dans `TECHS` (+ variante `TechId`, + `TechId::ALL`).
- Nouvelle recette : `RECIPES` (+ variante `RecipeId`), l'ajouter à un pool.
- Nouveau bâtiment : implémenter `Building`, variante de `BuildingKind` (label, blurb, cost, create).
  Son panneau d'inspection s'obtient en renvoyant un `Inspect` : aucune modification de l'UI.


## Livre de craft (B)

Il indique, pour chaque objet, la recette, la machine, la durée et la **chaîne de production complète**
(ex. Engrenage : minerai de fer -> Fonderie -> plaque de fer -> Assembleur -> engrenage), ainsi que les
ressources brutes nécessaires. Les entrées apparaissent au fil des recherches ; les autres sont en "???" avec un indice.
Il décrit aussi chaque bâtiment (coût, usage). Toute la logique est dans `craftbook.rs` (données dérivées des recettes et technos).

## Écrans, sons, sauvegarde

- `app.rs` : écran titre -> partie -> pause -> paramètres. `game.rs` ne connaît pas les menus.
- Musique et bruitages **synthétisés au lancement** (`audio.rs`) : aucun fichier audio à distribuer.
- Paramètres (volumes, plein écran, aide, sauvegarde auto) : `settings.txt`. Sauvegarde : `save.txt`.
  Dossier : `%APPDATA%\Foundry` (Windows), `~/Library/Application Support/Foundry` (Mac), `~/.local/share/Foundry` (Linux).
- Format de sauvegarde texte, une ligne par élément (`save.rs`). Chaque bâtiment écrit/relit lui-même son état
  (`save_state` / `load_state`) ; le terrain n'enregistre que ce qui a changé par rapport à la graine.
- Nouvelle partie = graine aléatoire (carte différente à chaque fois). Sauvegarde automatique à la sortie vers le menu principal.


## Rendu isométrique

- `iso.rs` : projection 2:1 et primitives (`Tile::block`, `disc`, `face_v`, `marker`...). Les bâtiments se dessinent
  uniquement avec ces primitives en coordonnées locales (u, v, hauteur) : ils ignorent la caméra et le zoom.
- `viewport.rs` : caméra (projection et projection inverse pour la souris, tuiles visibles, test de clic sur volume).
- `render.rs` : le monde en 4 passes pour la profondeur : eau (en contrebas) -> terre (falaises, sable, herbe, fleurs)
  -> ombres -> objets triés du fond vers l'avant, le joueur étant dessiné à son rang de profondeur.
- Le curseur vise le sol pour construire/miner, et le volume du bâtiment pour l'ouvrir ou le démonter.


## Progression (v4)

- **Nouvelles ressources** : sable et pétrole (plus loin du départ : il faut explorer), puis briques, verre, silicium,
  plastique, carburant, batteries, processeurs, pièces de fusée. Le pétrole ne se mine qu'avec une foreuse.
- **Électricité** : poteaux (relient bâtiments à 4,5 tuiles et poteaux à 7,5), générateurs (charbon ou carburant, 120 kW),
  panneaux solaires (40 kW, de jour seulement), accumulateurs (stockent l'excédent). Les machines avancées
  (foreuse électrique, fonderie électrique, raffinerie, assembleur avancé, pas de tir) ralentissent si le courant manque.
  Ouvrez n'importe quel bâtiment pour voir l'état de son réseau.
- **Jour et nuit** (8 minutes) : le solaire s'arrête la nuit, les lampadaires et les fonderies éclairent.
- **29 technologies** en 3 paliers (packs rouge, bleu, violet) : électricité, électronique, pétrochimie, batteries,
  microprocesseurs, énergie solaire, rendement, exosquelette... jusqu'au **Programme spatial**.
- **Objectif final** : produire 20 pièces de fusée et 20 carburants, les livrer au pas de tir, l'alimenter (300 kW)
  et attendre le compte à rebours.

## Architecture de l'électricité

- `building/mod.rs` : chaque bâtiment déclare son rôle (`PowerRole`) ; le trait expose `power_demand`,
  `power_capacity`, `set_power`, `set_load`, `energy`.
- `world/power.rs` : reconstruit le graphe (union-find sur les poteaux) quand un bâtiment change, puis équilibre
  chaque réseau à chaque pas : production, demande, charge/décharge des accumulateurs, consommation de combustible.
- Les anciennes sauvegardes (version 1) ne sont plus lisibles : le format a changé avec les nouveaux objets.


## Rendu détaillé (v5)

- **Terrain** : prairies claires/sombres et plaques de terre sèche en bruit continu (`field`), brins d'herbe, massifs de fleurs,
  cailloux ; berges avec sable humide ; falaises striées ; eau plus sombre en profondeur, vaguelettes, éclats, nénuphars, écume.
- **Végétation** : forêts (sapins et feuillus qui ondulent), buissons à baies, rochers. Jamais près du départ, et
  masqués par les bâtiments. Purement décoratifs (le joueur les traverse).
- **Gisements** propres à chaque ressource : rochers anguleux à veines (fer bleuté, cuivre orangé et patine verte, charbon
  luisant, pierre fissurée), dunes de sable avec rides, flaque de pétrole irisée avec bulles. Le nombre de rochers baisse avec le stock.
- **Icônes d'objets** redessinées : cailloux à facettes, lingots, engrenages à dents, circuits à pistes, fioles, jerrycan, etc.
- **Joueur** : marche animée (jambes, bras, pas de poussière), sac à dos, casque et visière, lampe frontale ; de face, de dos et de profil ;
  il se tourne vers ce qu'il mine et manie la pioche avec étincelles.
- **Ambiance** : ombres de nuages le jour, vignettage, halo de la lampe du joueur la nuit.


## Monde infini, filons et mode créatif (v6)

- **Monde infini** : le terrain est généré par morceaux de 16x16 tuiles, uniquement dans un rayon de 100 tuiles autour du
  joueur (`GENERATION_RADIUS`). Les morceaux inchangés très éloignés sont libérés (`KEEP_RADIUS`) et se régénèrent à
  l'identique : la génération est déterministe (graine + coordonnées). Le zoom arrière est limité (`MIN_ZOOM`) : on ne voit
  jamais le bord du monde généré.
- **Filons de 3 à 10 tuiles** : le monde est découpé en cellules de 11x11 tuiles ; chacune a une chance (`VEIN_CHANCE`) de
  contenir un filon, dont la forme est une petite croissance aléatoire. Quantité par tuile : 80 à 200 (`VEIN_AMOUNT_MIN/MAX`).
  Les filons de départ (un de chaque ressource) sont deux fois plus riches. Tout est réglable dans `config.rs`.
- **Mode créatif** (écran titre) : stock infini, toutes les technologies et recettes débloquées, construction gratuite et
  remboursement désactivé. Sa sauvegarde est séparée (`save_creative.txt`) de celle du mode survie (`save.txt`).
- **Sauvegarde** : seules les quantités de minerai modifiées et les bâtiments sont écrits (`T` et `B`). Les anciennes
  sauvegardes (formats 1 et 2) ne sont plus lisibles.
- Correction : les foreuses électriques épuisent désormais leur gisement comme les foreuses normales.


## Carte, structures et constructions (v7)

- **Carte (M)** : plein écran, orientée comme la vue du jeu (le haut de la carte = la touche Z). Elle reste volontairement
  sobre : terre en vert uni, eau en bleu, ruines en gris-brun. Les ressources ne sont pas affichées : c'est aux joueurs
  de les noter avec des repères. Elle montre les zones où vous êtes passé (rayon de 22 tuiles, cases de 4x4 tuiles),
  vos bâtiments et votre position. Glisser pour déplacer,
  molette pour zoomer. **Repères** : clic droit sur la carte (ou N pour votre position), saisie d'un nom, choix de
  couleur ; liste à droite (clic = centrer, x = supprimer), Suppr pour effacer le repère sélectionné. Tout est sauvegardé.
  Les cases explorées gardent leur couleur même quand le terrain lointain est libéré (`mapdata.rs`) ; les sauvegardes
  de l'ancienne carte détaillée sont converties à la lecture.
- **Structures à explorer** (`world/structures.rs`) : ruines générées de façon déterministe, hors du rayon de départ.
  Vieille usine (engrenages, fer, batteries, acier...), épave de voiture (cuivre, verre, plastique, carburant),
  laboratoire abandonné (circuits, silicium, processeurs, packs de science), cabane de mineur (charbon, pierre, minerais),
  station-service (carburant, plastique, batteries). Cliquez sur une caisse (rien de sélectionné) pour la fouiller :
  2 à 3 tirages pondérés dans la table du lieu, une seule fois ; elles brillent tant qu'elles sont pleines.
  Les plans sont de simples tableaux de caractères : en ajouter un = une entrée de `TEMPLATES` et une table de butin.
- **Constructions** (onglet Construction) : **Mur** (bloque le joueur), **Sol** (dalle : on peut construire dessus),
  **Passerelle** (sur l'eau : on y marche et on y construit ; débloquée par la recherche Logistique).
  Les sols et passerelles sont des surfaces (table à part), posées sous les autres bâtiments ; clic droit pour les retirer.
- **Murs transparents** : tout mur (ruine ou construit) situé devant le joueur, dans un carré de 2 tuiles, passe à 28 %
  d'opacité. L'opacité est une propriété de `Tile` (`faded`) : n'importe quel objet peut en profiter.
- Le « Pont » des convoyeurs s'appelle désormais **Croisement**.
- Format de sauvegarde 4 (lignes `E` explorées, `K` repères, `F` sols) : les versions précédentes ne sont plus lisibles.
