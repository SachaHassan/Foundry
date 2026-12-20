# Foundry

Mini jeu d'usine façon Factorio, en Rust + [macroquad](https://macroquad.rs).

    cargo run --release

Sous Linux, il faut les libs système habituelles (X11/ALSA/GL) : `libx11-dev libxi-dev libgl1-mesa-dev libasound2-dev`.

## Télécharger le jeu pour Windows

Sans installer Rust, ouvrir l'onglet **Actions** du dépôt, choisir une exécution
réussie du workflow **Rust**, puis télécharger l'artefact **foundry-windows**.
Extraire l'archive ZIP et lancer `foundry.exe`. Le workflow peut aussi être lancé
manuellement avec **Run workflow**.

## Contrôles

| Action | Touche |
|---|---|
| Déplacer la caméra | ZQSD / WASD / flèches (Shift = rapide), clic molette maintenu |
| Zoom | Molette |
| Choisir un bâtiment | 1 à 6 ou clic sur la barre |
| Pivoter | R |
| Construire | Clic gauche (maintenir pour peindre) |
| Détruire | Clic droit |

## Chaîne de production

Foreuse (sur minerai) -> Convoyeur -> Fonderie -> Convoyeur -> Assembleur -> Coffre

- Fonderie : minerai de fer/cuivre -> plaque
- Assembleur d'engrenages : 2 plaques de fer -> engrenage
- Assembleur de circuits : 1 plaque de fer + 3 plaques de cuivre -> circuit
- Les bâtiments sortent leur production sur la case devant eux (triangle blanc).

## Architecture

    src/
      main.rs        fenêtre + boucle
      game.rs        orchestration : entrées, simulation à pas fixe, rendu
      config.rs      toutes les constantes d'équilibrage
      direction.rs   Dir (Haut/Droite/Bas/Gauche)
      item.rs        Item + Inventory
      recipes.rs     recettes (données pures)
      viewport.rs    caméra : conversions monde <-> écran, zoom
      gfx.rs         petits utilitaires de dessin
      render.rs      dessin du terrain et des bâtiments
      ui.rs          HUD : barre de construction, stock, aide
      world/         grille, terrain procédural, transferts d'items
      building/      trait Building + une struct par type de bâtiment

## Ajouter un bâtiment

1. Créer `building/mon_batiment.rs` et implémenter le trait `Building`.
2. Ajouter une variante à `BuildingKind`, son `label()`, et un bras dans `create()` (`building/mod.rs`).
3. L'ajouter à `BuildingKind::HOTBAR` (et une touche dans `SLOT_KEYS` de `game.rs` si besoin).

Une nouvelle machine de craft = juste une recette dans `recipes.rs` + un `Crafter::new(...)`.
