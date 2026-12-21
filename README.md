# Foundry

Jeu d'usine façon Factorio, en Rust + [macroquad](https://macroquad.rs), rendu **2D isométrique**.

    cargo run --release

Pour générer l'exécutable optimisé : `cargo build --release`. Le binaire est créé dans
`target/release/foundry` (Linux/macOS) ou `target/release/foundry.exe` (Windows).

Sous Linux : `libx11-dev libxi-dev libgl1-mesa-dev libasound2-dev`.
Le workflow GitHub Actions (`.github/workflows/rust.yml`) vérifie la compilation et les tests.

## Jouer

Vous êtes un ouvrier (bonhomme orange) : vous vous déplacez, minez à la main et construisez
avec les ressources de votre sac. Plus de mode dieu.

| Action | Contrôle |
|---|---|
| Se déplacer | ZQSD / WASD / flèches |
| Zoom | Molette |
| Miner à la main | Rien de sélectionné + clic gauche maintenu sur un gisement |
| Choisir un bâtiment | 1-9, 0, - ou clic sur la barre (re-cliquer / X = désélectionner) |
| Construire | Clic gauche (maintenir pour peindre) — consomme le coût affiché |
| Pivoter | R (sur un bâtiment déjà posé : le re-poser dans une autre direction) |
| Démonter | Clic droit (coût remboursé, contenu récupéré) |
| Ouvrir un bâtiment | Clic gauche (rien de sélectionné) ou Maj + clic gauche |
| Inventaire + fabrication manuelle | E |
| Recherche | T |
| Livre de craft | B |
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
