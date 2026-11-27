# Tests manuels

`cargo test` couvre la logique pure (réglages, choix de source, analyse audio,
géométrie, Funky Mode). Ce qui suit dépend d'un vrai lecteur, d'écrans et de
Windows : à vérifier à la main avant une publication.

## Lecture

- [ ] Rien ne joue : « Aucune lecture en cours ».
- [ ] Spotify, Deezer, Apple Music, YouTube Music : titre, artiste, pochette,
      progression fluide.
- [ ] Pause, reprise, avance dans le morceau, changement de morceau.
- [ ] Fermer puis rouvrir le lecteur en cours de lecture : pas de plantage, la
      forme d'onde retombe puis repart.
- [ ] Un lecteur non autorisé (navigateur, VLC) est ignoré.
- [ ] Deux lecteurs : « Dernière lancée » puis « Ordre de la liste », sans
      pochette ni forme d'onde restées de l'autre.
- [ ] Désactiver une source dans l'onglet Sources prend effet immédiatement.

## Apparence

- [ ] Les 10 presets, en sombre, clair et couleurs dynamiques.
- [ ] Platine, Cassette, Billet en aluminium et graphite ; disque, bras,
      bobines, aiguilles, tampon « ENTRACTE », souche au changement de morceau.
- [ ] Pochette carrée, canvas, vinyle, aucune ; lueur ; fond flouté.
- [ ] Pochette absente ou minuscule : la couleur d'accent prend le relais.
- [ ] Animations Windows coupées : les presets matériels ne bougent plus.
- [ ] La forme d'onde suit le son du lecteur, pas celui des autres applications.

## Fenêtre

- [ ] Déplacement, verrouillage, click-through.
- [ ] Redimensionnement par les coins, « Taille d'origine ».
- [ ] Masquage en pause avec son délai, réapparition à la reprise.
- [ ] Quitter puis relancer : mêmes position, taille et réglages.
- [ ] Débrancher l'écran du widget : il revient sur un écran visible.
- [ ] Plusieurs écrans avec des échelles (DPI) différentes.
- [ ] Chaque entrée du menu de la zone de notification.
- [ ] `Ctrl+Alt+D` et `Ctrl+Alt+F`.
- [ ] Lancement avec Windows activé puis désactivé.
- [ ] « Recharger le widget ».

## Funky Mode

- [ ] Néon et LED ; couleurs pochette, aléatoire, unie.
- [ ] Intensité, vitesse, accent sur le 4e temps, stroboscope, lasers,
      indicateur de tempo.
- [ ] Réaction à une vraie musique ; retour au calme en pause et dans le silence.
- [ ] Les clics traversent les overlays ; un overlay par écran.
- [ ] Animations Windows coupées : ni mouvement ni flash.

## Ressources

- [ ] Mémoire et CPU en pause, en lecture, puis en Funky Mode (gestionnaire des
      tâches) ; comparer à [TECHNICAL.md](TECHNICAL.md#performances).
