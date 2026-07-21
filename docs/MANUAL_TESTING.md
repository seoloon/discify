# Tests manuels

Discify a des tests automatisés (`cargo test` côté Rust, `npm test` côté
frontend) pour la logique pure : PKCE, parsing des réponses Spotify, rate
limiting, migrations/corruption de `settings.json`, calcul de position
multi-écrans, validation des presets, interpolation de progression,
contrôles optimistic UI, sanitisation des thèmes importés.

Ce qui suit dépend réellement d'un compte Spotify, d'interactions OS
(déplacer une fenêtre, redémarrer l'app) ou du temps qui passe (expiration
de token) — non automatisé, à vérifier manuellement avant une publication.

## Prérequis

- Un compte Spotify (gratuit pour la lecture, **Premium requis** pour les
  contrôles — voir [SPOTIFY_SETUP.md](SPOTIFY_SETUP.md)).
- L'application lancée via `npm run tauri dev` ou un build.

## Checklist

- [ ] **Premier lancement** — l'app démarre sans Client ID configuré ; le
      widget affiche « En attente de connexion Spotify… » ; la fenêtre de
      paramètres explique comment créer une app Spotify et où coller le
      Client ID.
- [ ] **Connexion Spotify** — après avoir renseigné le Client ID et cliqué
      sur « Se connecter avec Spotify », le navigateur système s'ouvre,
      l'autorisation aboutit, et l'app revient à l'état connecté sans que
      l'utilisateur n'ait rien à copier-coller manuellement.
- [ ] **Affichage du morceau** — en lançant une lecture sur Spotify (sur
      n'importe quel appareil du compte), le widget affiche la pochette, le
      titre, l'artiste et une progression qui avance de façon fluide entre
      deux resynchronisations.
- [ ] **Play/pause** — cliquer pause dans le widget met effectivement
      Spotify en pause (et inversement), avec un retour visuel immédiat
      (optimistic UI) puis confirmé par le prochain poll.
- [ ] **Changement de preset** — changer de preset dans les paramètres met
      à jour le widget immédiatement (couleurs, forme, effets).
- [ ] **Déplacement du widget** — le widget se déplace en le glissant ; le
      mode verrouillé empêche ce déplacement ; le click-through laisse les
      clics traverser vers l'application en dessous.
- [ ] **Redémarrage et restauration de la position** — déplacer le widget,
      fermer l'app (quitter depuis le tray), la relancer : il réapparaît au
      même endroit.
- [ ] **Expiration puis refresh du token** — laisser l'app tourner plus
      longtemps que la durée de vie d'un access token Spotify (~1h) : la
      lecture continue de s'actualiser sans demander une reconnexion
      (`valid_access_token` doit rafraîchir silencieusement).
- [ ] **Perte de connexion** — couper le réseau pendant que l'app tourne :
      pas de crash, le widget affiche un état d'erreur lisible, et reprend
      normalement une fois le réseau rétabli.
- [ ] **Aucun device actif** — fermer Spotify partout (aucun appareil
      actif) : le widget affiche clairement qu'aucune lecture n'est en
      cours plutôt qu'une erreur brute ; toute tentative de contrôle
      affiche un message clair plutôt qu'une erreur technique.
- [ ] **Compte non Premium** — avec un compte gratuit, les contrôles de
      lecture échouent avec un message expliquant que Premium est requis,
      plutôt que de sembler fonctionner silencieusement.
- [ ] **Import/export de preset** — exporter un preset (copié dans le
      presse-papiers), le coller dans le champ d'import : le preset importé
      apparaît et s'applique correctement.

## Limites connues à vérifier par OS

Voir [BUILDING.md](BUILDING.md#limitations-par-os) pour le détail — en
particulier le click-through et le always-on-top sous Linux/Wayland, qui
dépendent du compositeur et peuvent ne pas fonctionner du tout.
