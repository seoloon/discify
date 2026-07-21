# Tests manuels

Discify a des tests automatisés (`cargo test` côté Rust, `npm test` côté
frontend) pour la logique pure : PKCE, parsing des réponses Spotify, rate
limiting, migrations/corruption de `settings.json`, calcul de position
multi-écrans, validation des réglages d'apparence, interpolation de
progression, contrôles optimistic UI.

Ce qui suit dépend réellement d'un compte Spotify, d'interactions OS
(déplacer une fenêtre, redémarrer l'app) ou du temps qui passe (expiration
de token) — non automatisé, à vérifier manuellement avant une publication.

## Prérequis

- Un compte Spotify (gratuit pour la lecture, **Premium requis** pour les
  contrôles — voir [SPOTIFY_SETUP.md](SPOTIFY_SETUP.md)).
- L'application lancée via `npm run dev` ou un build.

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
- [ ] **Changement d'apparence** — changer l'apparence du lecteur ou de la
      pochette, activer le glow/flou/couleurs dynamiques dans les
      paramètres met à jour le widget immédiatement, et la fenêtre se
      redimensionne pour s'adapter à la nouvelle apparence.
- [ ] **Déplacement du widget** — le widget se déplace librement en le
      glissant, à n'importe quelle position sur n'importe quel écran ; le
      mode verrouillé empêche ce déplacement ; le click-through laisse les
      clics traverser vers l'application en dessous.
- [ ] **Masquage automatique en pause** — avec l'option activée, le widget
      se masque après le délai configuré une fois la lecture en pause, et
      réapparaît dès la reprise de la lecture.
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
- [ ] **Latence des contrôles** — après un play/pause/suivant/précédent, le
      widget confirme l'état réel en moins d'une seconde (refetch immédiat
      après la commande), pas seulement au prochain poll.

## Limites connues à vérifier par OS

Voir [BUILDING.md](BUILDING.md#limitations-par-os) pour le détail — en
particulier le click-through et le always-on-top sous Linux/Wayland, qui
dépendent du compositeur et peuvent ne pas fonctionner du tout.
