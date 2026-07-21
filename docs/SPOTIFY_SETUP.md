# Configurer Spotify pour Discify

Discify se connecte à *votre* compte Spotify via OAuth 2.0 (Authorization
Code + PKCE). Aucun secret n'est embarqué dans l'application — vous devez
créer votre propre application sur le Spotify Developer Dashboard et
renseigner son Client ID dans Discify.

## 1. Créer une application Spotify

1. Rendez-vous sur le [Spotify Developer Dashboard](https://developer.spotify.com/dashboard).
2. Connectez-vous avec votre compte Spotify (gratuit ou Premium — voir la
   note sur les contrôles de lecture ci-dessous).
3. Cliquez sur **Create app**.
4. Renseignez un nom et une description quelconques (ex. « Discify »).

## 2. Ajouter la Redirect URI

Dans les paramètres de l'application (**Edit Settings**), ajoutez exactement
cette Redirect URI :

```
http://127.0.0.1:41539/callback
```

C'est un port fixe utilisé par le serveur local temporaire de Discify pour
recevoir la réponse d'autorisation — Spotify exige une correspondance
exacte, `localhost` n'est pas accepté (seul `127.0.0.1` l'est).

Cochez **Web API** dans les API utilisées, puis enregistrez.

## 3. Copier le Client ID

Sur la page de l'application, copiez le **Client ID** affiché en haut. Le
**Client Secret** n'est jamais nécessaire — Discify ne le demande à aucun
moment.

## 4. Connecter Discify

Dans la fenêtre de paramètres de Discify, collez le Client ID puis cliquez
sur **Se connecter avec Spotify**. Votre navigateur s'ouvre pour
l'autorisation ; une fois acceptée, vous pouvez revenir à Discify.

## Limitation Spotify Premium

Sans compte Premium, Spotify n'autorise aucun contrôle de lecture à distance
(play/pause/suivant/précédent/volume/etc.) — seule la lecture du morceau en
cours reste disponible. Discify affichera cette limitation plutôt que de
prétendre que les contrôles fonctionnent.

## Dépannage

- **« Impossible d'ouvrir le port local 41539 »** : un autre programme
  utilise déjà ce port. Fermez-le puis réessayez.
- **Le navigateur s'ouvre mais rien ne se passe ensuite dans Discify** :
  vérifiez que la Redirect URI enregistrée dans le dashboard Spotify
  correspond exactement à `http://127.0.0.1:41539/callback`.
