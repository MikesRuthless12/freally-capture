# Freally Capture — fr
#
# Fluent (.ftl). Keys must match en.ftl exactly; `npm run i18n:lint` fails the
# build on any missing or extra key. English is layered under every locale, so a
# key that slips through still renders in English rather than as a raw id.
#
# Do not reorder: keys are grouped as they appear in the UI.


# --- core ---
studio-mode = Mode Studio
toggle-on = activé
toggle-off = désactivé
stats = Statistiques
core-ok = cœur OK
hide-stats-dock = Masquer le panneau de statistiques
show-stats-dock = Afficher le panneau de statistiques


# =============================================================
# --- shell ---
# =============================================================
# shell
# Extracted from ui/src/App.tsx, ui/src/panels/PreviewPanel.tsx,
# ui/src/panels/RemoteSessionBar.tsx.
# Reuses existing en.ftl keys (do NOT redefine here): studio-mode, toggle-on,
# toggle-off, stats, core-ok, hide-stats-dock, show-stats-dock.

# --- App shell (App.tsx) ---
app-save-error = Impossible d'enregistrer les paramètres — la modification ne survivra pas à un redémarrage.
studio-mode-leave = Quitter le mode Studio
studio-mode-enter-title = Mode Studio — modifiez une scène d'aperçu, puis validez-la vers le programme avec une transition
vertical-canvas-title = Le second canevas de sortie (vertical 9:16) — enregistrable et diffusable indépendamment
app-version = v{ $version }
core-error = cœur ERREUR
core-unreachable = cœur inaccessible (mode navigateur)
connecting-to-core = connexion au cœur…
filters-source-fallback = Source

# --- Program preview (PreviewPanel.tsx) ---
preview-program-label = Aperçu du programme
preview-program-output = Sortie programme
preview-canvas-editor = Éditeur de canevas
preview-px-to-edge-label = Pixels jusqu'aux bords du cadre
preview-px-to-edge = px jusqu'au bord G { $left } · H { $top } · D { $right } · B { $bottom }
preview-program-heading = Programme
preview-no-gpu = Aucun adaptateur GPU utilisable n'a été trouvé — le compositeur ne peut pas fonctionner sur cette machine.
preview-starting-compositor = Démarrage du compositeur…
preview-empty-scene = Cette scène est vide — ajoutez une source dans Sources, puis déplacez-la, redimensionnez-la et faites-la pivoter directement ici sur le canevas.
preview-fps = { $fps } fps
preview-dropped = { $dropped } perdues

# --- Remote session bar (RemoteSessionBar.tsx) ---
remote-invite-received = Lien d'invitation reçu
remote-join-with-webcam = Rejoindre avec la webcam
remote-dismiss = Ignorer
remote-you-are-guest = Vous êtes un invité distant
remote-share-view-title = Partagez votre écran vers l'application de l'invité (il voit votre vue en direct)
remote-stop-sharing-view = Arrêter le partage de la vue
remote-share-my-view = Partager ma vue
remote-allow-center-title = Autoriser l'invité à changer quelle vue occupe le centre (vous gardez le contrôle et pouvez reprendre à tout moment)
remote-guest-switching = Changement par l'invité :
remote-stop-screen = Arrêter l'écran
remote-share-screen = Partager l'écran
remote-share-screen-title-guest = Partagez votre écran avec l'hôte (il devient une source qu'il peut centrer)
remote-center-request-label = Demande de vue centrale
remote-center = Centrer
remote-center-my-cam = Ma caméra
remote-center-my-screen = Mon écran
remote-center-host-view = Vue de l'hôte
remote-end-session = Terminer la session
remote-leave = Quitter
remote-host-view-heading = Vue de l'hôte
remote-host-shared-view-label = La vue partagée de l'hôte
remote-guest-position-label = Position de l'invité
remote-put-guest = Placer l'invité { $position }
remote-remove-title = Retirer l'invité — il peut rejoindre à nouveau avec le même lien
remote-remove = Retirer
remote-ban-title = Bannir l'invité — le bloque et invalide le lien d'invitation
remote-ban = Bannir
remote-guest-self-muted = invité en sourdine
remote-unmute-guest = Réactiver le son de l'invité
remote-mute-guest = Couper le son de l'invité
remote-muted-by-host = Coupé par l'hôte
remote-unmute-mic = Réactiver le micro
remote-mute-mic = Couper le micro
remote-waiting-for-host = en attente de l'hôte


# =============================================================
# --- sources-rail ---
# =============================================================
# sources-rail

# Generic fallbacks used where a source/video name is missing
sources-fallback-name = source
sources-fallback-video = vidéo
sources-fallback-error = erreur
sources-kind-unknown = ?
sources-missing-source = (source manquante)

# Kind badges (small uppercase tag on each source row)
sources-badge-display = Écran
sources-badge-window = Fenêtre
sources-badge-portal = Portail
sources-badge-camera = Caméra
sources-badge-image = Image
sources-badge-media = Média
sources-badge-guest = Invité
sources-badge-color = Couleur
sources-badge-text = Texte
sources-badge-scene = Scène
sources-badge-slides = Diapos
sources-badge-chat = Chat
sources-badge-audio-in = Entrée audio
sources-badge-audio-out = Sortie audio
sources-badge-app-audio = Audio d'app
sources-badge-test-bars = Barres
sources-badge-test-grid = Grille
sources-badge-test-sweep = Balayage
sources-badge-test-tone = Ton
sources-badge-test-sync = Sync
sources-badge-timer = Minuteur

# Add-source menu items
sources-add-display = Capture d'écran
sources-add-window = Capture de fenêtre
sources-add-game = Capture de jeu (à lire d'abord)
sources-add-webcam = Périphérique de capture vidéo
sources-add-image = Image
sources-add-media = Média (fichier vidéo/image)
sources-add-remote-guest = Invité distant (essai P2P)
sources-add-color = Couleur
sources-add-text = Texte
sources-add-timer = Minuteur / Horloge
sources-add-nested-scene = Scène imbriquée
sources-add-slideshow = Diaporama d'images
sources-add-chat-overlay = Overlay de chat en direct
sources-add-test-signal = Signal de test
sources-add-audio-input = Capture d'entrée audio
sources-add-audio-output = Capture de sortie audio
sources-add-app-audio = Audio d'application (Windows)
sources-add-background-music = Musique de fond…
sources-background-music-note = Joue en boucle, audible dans l'aperçu et enregistré/diffusé. Pour utiliser la musique au lieu du son d'une vidéo, coupez la piste Backdrop de la vidéo.
sources-background-music-count = { $n } pistes
sources-background-music-shuffle = Aléatoire
sources-add-existing = Source existante…

# Panel header + toolbar buttons
sources-panel-title = Sources
sources-group-title = Grouper des sources — choisissez au moins deux éléments, puis Créer le groupe ; les éléments groupés se déplacent et s'affichent/se masquent ensemble
sources-group-aria = Grouper les sources
sources-arrange = Disposer : écran + coins
sources-add-source = Ajouter une source

# Empty state
sources-empty = Aucune source dans cette scène — ajoutez une Capture d'écran, une Fenêtre, une Webcam, une Image, une Couleur ou du Texte avec « + ». Déplacez-les, redimensionnez-les et faites-les pivoter sur le canevas ; les boutons de droite réordonnent la pile.

# Per-row controls
sources-already-in-group = Déjà dans { $name }
sources-pick-for-new-group = Choisir pour le nouveau groupe
sources-pick-item-for-group = Choisir { $name } pour le nouveau groupe
sources-hide = Masquer
sources-show = Afficher
sources-hide-item = Masquer { $name }
sources-show-item = Afficher { $name }
sources-stream-hide = Masquer sur le stream
sources-stream-show = Afficher sur le stream
sources-stream-hide-item = Masquer { $name } sur le stream
sources-stream-show-item = Afficher { $name } sur le stream
sources-record-hide = Masquer dans l'enregistrement
sources-record-show = Afficher dans l'enregistrement
sources-record-hide-item = Masquer { $name } dans l'enregistrement
sources-record-show-item = Afficher { $name } dans l'enregistrement
sources-unfocus-title = Défocaliser — rétablir la disposition
sources-focus-title = Focaliser — remplir le canevas (mettre en avant l'intervenant)
sources-unfocus-item = Défocaliser { $name }
sources-focus-item = Focaliser { $name }
sources-center-title = Centrer — en faire la vue centrale partagée (les caméras passent sur le rail)
sources-center-item = Centrer { $name }
sources-rename-item = Renommer { $name }
sources-in-group = Dans le groupe { $name }

# Row status + retry
sources-retry-error = Réessayer — { $message }
sources-retry-item = Réessayer { $name }
sources-status-error = état : erreur
sources-open-privacy-title = Ouvrir les paramètres de confidentialité macOS pour cette autorisation
sources-open-privacy-item = Ouvrir les paramètres de confidentialité pour { $name }
sources-privacy-settings-button = paramètres
sources-status-starting = démarrage…
sources-status-live = en direct
sources-status-aria = état : { $state }

# Media row pause/resume
sources-media-resume-title = Reprendre la vidéo (en direct sur le flux)
sources-media-pause-title = Mettre la vidéo en pause — fige l'image et coupe le son, en direct sur le flux
sources-media-resume-item = Reprendre { $name }
sources-media-pause-item = Mettre en pause { $name }

# Hover controls
sources-unlock = Déverrouiller
sources-lock = Verrouiller
sources-unlock-item = Déverrouiller { $name }
sources-lock-item = Verrouiller { $name }
sources-raise-title = Monter dans la pile
sources-raise-item = Monter { $name }
sources-lower-title = Descendre dans la pile
sources-lower-item = Descendre { $name }
sources-filters-title = Filtres et fusion
sources-filters-item = Filtres pour { $name }
sources-properties-title = Propriétés
sources-properties-item = Propriétés de { $name }
sources-remove-title = Retirer de cette scène
sources-remove-item = Retirer { $name }

# Grouping footer
sources-create-group = Créer le groupe ({ $count })
sources-cancel = Annuler

# Groups list
sources-groups-aria = Groupes de sources
sources-hide-group = Masquer le groupe
sources-show-group = Afficher le groupe
sources-item-count = · { $count } éléments
sources-ungroup-title = Dégrouper — les éléments restent où ils sont
sources-ungroup-item = Dégrouper { $name }

# Live Chat Overlay picker
sources-chat-title = Ajouter un overlay de chat en direct
sources-chat-youtube-label = YouTube — URL de chaîne, de vidéo (watch) ou live_chat (sans clé, sans connexion)
sources-chat-youtube-placeholder = https://www.youtube.com/@votrechaine  ·  ou une URL watch?v=
sources-chat-twitch-label = Twitch — nom de la chaîne (lecture anonyme, sans compte)
sources-chat-twitch-placeholder = votrechaine
sources-chat-kick-label = Kick — identifiant (slug) de la chaîne (point d'accès public, au mieux)
sources-chat-kick-placeholder = votrechaine
sources-chat-note = Les messages apparaissent avec un horodatage h:mm:ss AM/PM sur fond transparent (par défaut en haut à droite ; déplacez-le où vous voulez). Un afflux de chat ne fait qu'évacuer les anciennes lignes — il ne peut jamais bloquer le flux ni l'enregistrement. Le chat Facebook nécessite votre propre jeton Graph et n'est pas encore implémenté — il n'est jamais requis et ne bloque jamais les plateformes ci-dessus.
sources-chat-add = Ajouter l'overlay de chat
sources-chat-default-name = Chat en direct

# Image Slideshow picker
sources-slideshow-title = Ajouter un diaporama d'images
sources-slideshow-empty = Aucune image pour l'instant — Parcourir les ajoute dans l'ordre.
sources-slideshow-remove-slide = Retirer la diapo { $number }
sources-slideshow-browse = Parcourir les images…
sources-slideshow-per-slide-label = Par diapo (ms)
sources-slideshow-crossfade-label = Fondu enchaîné (ms, 0 = coupe)
sources-slideshow-loop-label = Boucle (désactivé = garder la dernière diapo)
sources-slideshow-shuffle-label = Mélanger à chaque cycle
sources-slideshow-note = Le fondu enchaîné mélange des images de même taille ; des tailles différentes se coupent net à la limite (pas de redimensionnement silencieux).
sources-slideshow-add = Ajouter le diaporama ({ $count })

# Nested Scene picker
sources-nested-title = Ajouter une scène imbriquée
sources-nested-empty = Aucune autre scène à imbriquer — ajoutez d'abord une deuxième scène.
sources-nested-scene-name = Scène : { $name }
sources-nested-note = La scène imbriquée s'affiche en direct à la taille du canevas programme et suit ses propres modifications ; les transformations, filtres et fusions s'y appliquent comme à toute source. Ses sources audio rejoignent le mix lorsqu'une scène qui l'affiche est au programme.

# Display / Window capture picker
sources-capture-display-title = Ajouter une capture d'écran
sources-capture-window-title = Ajouter une capture de fenêtre
sources-capture-looking = Recherche de sources…
sources-capture-none-displays = Rien à capturer ici — aucun écran trouvé.
sources-capture-none-windows = Rien à capturer ici — aucune fenêtre trouvée.
sources-capture-portal-note = Sous Wayland, la boîte de dialogue système choisit l'écran ou la fenêtre — les applications ne peuvent pas capturer globalement là-bas, c'est donc la voie honnête (et la seule).
sources-capture-window-note = Les aperçus se mettent à jour en direct. Une fenêtre réduite affiche sa dernière image (ou aucune) jusqu'à ce que vous la restauriez.
sources-thumb-no-preview = pas d'aperçu
sources-thumb-loading = chargement…

# Video Capture Device picker
sources-webcam-title = Ajouter un périphérique de capture vidéo
sources-webcam-looking = Recherche de caméras…
sources-webcam-none = Aucune caméra ni carte de capture trouvée.
sources-webcam-format-label = Format
sources-webcam-format-auto-loading = Auto (chargement des formats…)
sources-webcam-format-auto = Auto (résolution la plus élevée)
sources-webcam-card-presets-label = Préréglages de carte :
sources-webcam-preset-title = Sélectionner le mode { $label } annoncé par cette carte
sources-webcam-add = Ajouter la caméra

# Audio Input / Output capture picker
sources-audio-output-title = Ajouter une capture de sortie audio
sources-audio-input-title = Ajouter une capture d'entrée audio
sources-audio-default-output = Sortie par défaut (ce que vous entendez)
sources-audio-default-input = Entrée par défaut
sources-audio-looking = Recherche de périphériques audio…
sources-audio-none-output = Aucun périphérique de capture audio du bureau trouvé ici.
sources-audio-none-input = Aucun microphone ni entrée ligne trouvé.
sources-audio-input-note = Les tranches du mixeur reçoivent un VU-mètre, un fader, une coupure du son, du monitoring, des filtres (débruitage, gate, compresseur…) et l'affectation de pistes. Tout reste sur cette machine.

# Application Audio picker
sources-appaudio-title = Ajouter l'audio d'application
sources-appaudio-looking = Recherche d'applications émettant du son…
sources-appaudio-none = Aucune application n'émet de son pour l'instant — lancez la lecture dans l'application, puis actualisez.
sources-appaudio-refresh = ⟳ Actualiser
sources-appaudio-note = Capture exactement l'audio de cette application — son propre VU, fader, coupure du son, filtres et piste.

# Game Capture picker
sources-game-title = Capture de jeu
sources-game-checking = Vérification…
sources-game-use-portal = Utiliser la capture d'écran (Portail)
sources-game-use-window = Utiliser plutôt la capture de fenêtre
sources-game-accept = Accepter le risque et choisir un jeu
sources-game-pick = Choisissez la fenêtre du jeu à capturer. Elle reste accrochée seulement pendant que vous jouez.

# Image picker
sources-image-title = Ajouter une image
sources-image-file-label = Fichier image (PNG, JPEG, BMP, GIF, WebP…)
sources-image-add = Ajouter l'image

# Path field
sources-browse = Parcourir…

# Media picker
sources-media-title = Ajouter un média
sources-media-file-label = Fichier multimédia (mp4, mkv, webm, mov, .frec ou une image)
sources-media-loop-label = Boucle (redémarrer depuis le début à la fin)
sources-media-note = .frec se lit via le codec propriétaire freally-video — rien à télécharger. Les formats de diffusion (mp4/mkv/webm/…) se décodent via le composant FFmpeg à la demande ; leur audio arrive dans le mixeur comme sa propre tranche.
sources-media-add = Ajouter le média

# Invite expiry options
sources-ttl-15min = 15 min
sources-ttl-30min = 30 min
sources-ttl-1hour = 1 heure
sources-ttl-1day = 1 jour

# Remote Guest form
sources-remote-copy-failed = copie impossible — sélectionnez le lien et copiez-le manuellement
sources-remote-join-failed = échec de la connexion : { $error }
sources-remote-title = Invité distant (essai P2P)
sources-remote-host-heading = Hôte — inviter un invité
sources-remote-start-hosting = Démarrer l'hébergement
sources-remote-expires-label = Expire
sources-remote-invite-expiry-aria = Expiration de l'invitation
sources-remote-invite-link-aria = Lien d'invitation
sources-remote-copied = Copié ✓
sources-remote-copy = Copier
sources-remote-share-note = Partagez ce lien (Discord / SMS / e-mail). Il porte votre session et expire au délai défini. L'invité l'ouvre et rejoint avec sa webcam.
sources-remote-qr-note = Scannez sur un téléphone pour rejoindre directement depuis le navigateur — caméra + micro, sans installation. Le lien freally:// copiable ci-dessus s'ouvre dans Freally Capture sur une machine qui l'a.
sources-remote-guest-heading = Invité — rejoindre avec une invitation
sources-remote-paste-placeholder = collez le lien d'invitation
sources-remote-invite-input-aria = Lien d'invitation
sources-remote-join = Rejoindre avec la webcam
sources-remote-session-note = Les contrôles de session en direct (couper le son, terminer) restent sur la barre en haut de la fenêtre principale — vous pouvez fermer cette boîte de dialogue.
sources-remote-stop-session = Arrêter la session

# Invite QR
sources-invite-qr-aria = QR code du lien d'invitation

# Remote device pickers
sources-devices-output-unavailable = routage de sortie indisponible — lecture sur le périphérique par défaut
sources-devices-mic-test-failed = échec du test micro : { $error }
sources-devices-heading = Périphériques audio de la session
sources-devices-microphone-label = Microphone
sources-devices-microphone-aria = Microphone de la session
sources-devices-system-default = Valeur par défaut du système
sources-devices-output-label = Sortie
sources-devices-output-aria = Sortie audio de la session
sources-devices-stop-test = Arrêter le test
sources-devices-test = Test — entendez-vous
sources-devices-testing-note = parlez dans le micro — vous entendez les périphériques sélectionnés en direct
sources-devices-idle-note = renvoie votre micro vers la sortie (un casque évite le larsen)

# TURN relay section
sources-turn-save-failed = enregistrement impossible : { $error }
sources-turn-summary = Réseau — relais TURN optionnel (avancé)
sources-turn-note-1 = Les sessions se connectent directement (P2P) — gratuit, sans relais nécessaire. Si les DEUX côtés sont derrière des NAT stricts, la voie directe peut échouer ; un relais TURN que vous hébergez vous-même achemine alors le média. Ignorer ceci convient — la plupart des connexions fonctionnent en direct uniquement.
sources-turn-note-2 = Option gratuite : le palier « Always Free » d'Oracle Cloud exécute coturn sans frais (remarque : Oracle demande une carte de crédit à l'inscription, mais l'offre Always-Free reste gratuite). Étapes : 1) créez la VM gratuite, 2) installez coturn, 3) ouvrez l'UDP 3478, 4) définissez un utilisateur/mot de passe, 5) saisissez turn:ip-de-votre-vm:3478 + les identifiants ici. Votre identifiant reste dans votre fichier de paramètres local et n'est jamais journalisé.
sources-turn-url-label = URL TURN
sources-turn-url-placeholder = turn:host:3478 (vide = direct uniquement)
sources-turn-url-aria = URL TURN
sources-turn-username-label = Nom d'utilisateur
sources-turn-username-aria = Nom d'utilisateur TURN
sources-turn-credential-label = Identifiant
sources-turn-credential-aria = Identifiant TURN
sources-turn-note-3 = Le relais s'active une fois les trois champs renseignés (un serveur TURN exige les identifiants) et s'applique à la prochaine session que vous démarrez ou rejoignez. Vérifiez-le avec un appel de test en relais uniquement entre vos deux machines.
sources-turn-settings-unavailable = paramètres indisponibles (mode navigateur)

# Color picker
sources-color-title = Ajouter une couleur
sources-color-label = Couleur
sources-color-width-label = Largeur
sources-color-height-label = Hauteur
sources-color-add = Ajouter la couleur
sources-testsignal-title = Ajouter un signal de test
sources-testsignal-pattern-label = Motif
sources-testsignal-bars = Barres de couleur SMPTE
sources-testsignal-grid = Grille de calibrage
sources-testsignal-sweep = Balayage de mouvement
sources-testsignal-tone = Tonalité 1 kHz (−20 dBFS)
sources-testsignal-flash-beep = Flash + bip de synchro A/V
sources-testsignal-note = Vérifiez scènes, encodeurs, projecteurs et destinations de diffusion sans caméra branchée. Le motif flash + bip alimente l'atelier de synchro A/V.
sources-testsignal-add = Ajouter le signal de test
sources-timer-title = Ajouter un minuteur
sources-timer-mode-label = Mode
sources-timer-wall-clock = Horloge
sources-timer-countdown = Compte à rebours
sources-timer-stopwatch = Chronomètre
sources-timer-since-live = Temps depuis le direct
sources-timer-since-recording = Temps depuis l'enregistrement
sources-timer-note = La durée, le format, le style et les actions de fin de compte se règlent dans les Propriétés de la source.
sources-timer-add = Ajouter le minuteur

# Text picker
sources-text-title = Ajouter du texte
sources-text-label = Texte
sources-text-default = Texte
sources-text-color-label = Couleur
sources-text-color-aria = Couleur du texte
sources-text-size-label = Taille (px)
sources-text-note = La police, l'alignement, le retour à la ligne et le sens RTL se règlent dans les propriétés de la source. La police Noto Sans intégrée (arabe/hébreu inclus) est celle par défaut — identique sur chaque machine.
sources-text-add = Ajouter le texte

# Existing source picker
sources-existing-title = Ajouter une source existante
sources-existing-empty = Aucune source n'existe encore — ajoutez-en une à une scène d'abord. Les sources existantes sont partagées : en renommer ou en reconfigurer une met à jour toutes les scènes qui l'affichent.

# Screen + corners layout
sources-slot-off = Désactivé
sources-slot-center = Centre (écran)
sources-slot-top-left = En haut à gauche
sources-slot-top-right = En haut à droite
sources-slot-bottom-left = En bas à gauche
sources-slot-bottom-right = En bas à droite
sources-layout-title = Disposer : écran + coins
sources-layout-empty = Ajoutez d'abord une capture d'écran et une ou plusieurs caméras à cette scène, puis disposez-les ici.
sources-layout-note = Placez un écran au centre et jusqu'à quatre caméras dans les coins — votre disposition explicatif / podcast. Chaque coin accueille une webcam, une fenêtre d'appel capturée ou un clip média. Vous pouvez ensuite les déplacer sur le canevas.
sources-layout-slot-aria = Emplacement pour { $name }
sources-layout-apply = Appliquer la disposition


# =============================================================
# --- docks ---
# =============================================================
# docks
# Extracted from ui/src/panels/{ControlsDock,MixerDock,StatsDock,ScenesRail}.tsx
# The Stats panel title reuses the existing `stats` key (not redefined here).

# --- ControlsDock.tsx ---
controls-title = Contrôles
controls-start-stop-title-stop = Arrêter et finaliser l'enregistrement
controls-start-stop-title-start = Enregistrer le flux programme avec la configuration Paramètres → Sortie
controls-finalizing = ◌ Finalisation…
controls-stop-recording = ■ Arrêter l'enregistrement
controls-start-recording = ● Démarrer l'enregistrement
controls-marker-title = Déposer un marqueur de chapitre à cet instant — il arrive dans l'ENREGISTREMENT (chapitres mkv ou fichier annexe). Les marqueurs de flux côté plateforme nécessitent des comptes de plateforme, que cette application ne demande jamais.
controls-marker = ◈ Marqueur
controls-iso-lanes = Pistes ISO enregistrées en parallèle du programme : { $count }
controls-pause-title-resume = Reprendre — le fichier continue comme une seule chronologie continue
controls-pause-title-pause = Pause — aucune image n'est écrite ; reprendre continue le même fichier lisible
controls-resume-recording = ▶ Reprendre l'enregistrement
controls-pause-recording = ⏸ Mettre l'enregistrement en pause
controls-reactions-label = Réactions (intégrées au programme)
controls-reactions-title = Faites flotter une réaction sur le programme — enregistrée ET diffusée, pour que la relecture montre l'instant exact. Les spectateurs du chat les déclenchent aussi (leur emoji de réaction flotte automatiquement) ; un afflux ne fait que limiter ce qui est à l'écran.
controls-react = Réagir { $emoji }
controls-virtual-camera = ⌁ Démarrer la caméra virtuelle
controls-virtual-camera-stop = ⌁ Arrêter la caméra virtuelle
controls-virtual-camera-ready = Publie le programme comme une caméra que les autres applications peuvent choisir.
controls-saved = Enregistré : { $path }

# --- MixerDock.tsx ---
mixer-title = Mixeur audio
mixer-monitor-error = monitoring : { $error }
mixer-switch-to-horizontal = Passer aux tranches horizontales
mixer-switch-to-vertical = Passer aux tranches verticales
mixer-layout-aria-vertical = Disposition du mixeur : verticale — passer à l'horizontale
mixer-layout-aria-horizontal = Disposition du mixeur : horizontale — passer à la verticale
mixer-empty = Aucune source audio dans cette scène — ajoutez une Capture d'entrée audio (micro) ou une Capture de sortie audio (audio du bureau) avec « + » dans Sources. Les tranches reçoivent un VU-mètre, un fader, une coupure du son, du monitoring, des filtres et l'affectation de pistes.
mixer-advanced-title = Audio — { $name }
mixer-loudness-label = Loudness du programme (LUFS)
mixer-lufs = LUFS
mixer-momentary-title = Loudness momentané (400 ms)
mixer-short-term-title = Loudness à court terme (3 s)
mixer-lufs-short = S { $value }
mixer-monitor-label = Monitoring
mixer-monitor-device-aria = Périphérique de sortie du monitoring
mixer-default-output = Sortie par défaut
mixer-routing = Routage
mixer-routing-title = Routage de la sortie audio

# --- RoutingMatrixDialog.tsx (CAP-N30) ---
routing-title = Routage audio
routing-intro = Affectez les tranches aux bus de pistes, puis envoyez n'importe quel bus vers une sortie physique — une alimentation pour un enregistreur matériel, des enceintes dans une autre pièce ou un retour casque sur une piste libre. Le monitoring conserve son propre périphérique ; ces routages s'ajoutent par-dessus, donc sans aucun défini le mixage reste inchangé.
routing-sends-title = Envois vers les pistes
routing-no-strips = Aucune source audio dans cette scène.
routing-source = Source
routing-track = Piste { $n }
routing-send-aria = Envoyer { $source } vers la piste { $n }
routing-outputs-title = Sorties physiques
routing-master = Master
routing-off = Désactivé
routing-default-output = Sortie par défaut
routing-device-aria = Périphérique de sortie pour { $bus }
routing-trim-aria = Trim de sortie pour { $bus }
routing-trim-db = { $db } dB
routing-muted = Muet
routing-device-error = Périphérique indisponible

# --- DuckingMatrixDialog.tsx (CAP-N31) ---
mixer-ducking = Ducking
mixer-ducking-title = Matrice de ducking
ducking-title = Matrice de ducking
ducking-intro = Chaque source peut atténuer toutes les autres. Une cellule abaisse la cible (colonne) dès que le déclencheur (ligne) parle — choisissez une cellule pour régler sa profondeur, son seuil et son timing. Chaque paire est son propre ducking, donc une tranche peut être atténuée par plusieurs déclencheurs à la fois.
ducking-need-two = Ajoutez au moins deux sources audio pour les atténuer l'une par l'autre.
ducking-trigger-target = Déclencheur ↓ / Cible →
ducking-cell-aria = { $trigger } atténue { $target }
ducking-pair = { $trigger } → { $target }
ducking-remove = Retirer
ducking-amount = Quantité
ducking-threshold = Seuil
ducking-attack = Attaque
ducking-release = Relâchement
ducking-unit-db = dB
ducking-unit-ms = ms

# --- Loudness normalization (CAP-N34) ---
loudness-title = Normalisation du loudness
loudness-intro = Amène progressivement le programme vers une cible de loudness avec un plafond de crête, pour que votre flux et vos enregistrements atteignent un niveau constant. Lent et doux — il guide, sans jamais pomper.
loudness-enable = Amener le programme à la cible
loudness-target = Cible
loudness-target-option = { $target } LUFS
loudness-ceiling = Plafond de crête (dBFS)
loudness-note = −14 LUFS convient à une lecture de type YouTube ; −16 est une cible de streaming courante ; −23 correspond à la diffusion EBU R128. La même cible est utilisée par l'action Normaliser après l'enregistrement.
ltc-badge = LTC
ltc-title = Timecode SMPTE (LTC)
ltc-intro = Génère un timecode linéaire SMPTE sur une piste et lis le LTC entrant depuis n'importe quelle entrée audio — timecode audio classique pour synchroniser enregistreurs et caméras externes en post. Entièrement hors ligne.
ltc-generate = Générer le LTC sur une piste
ltc-track = Piste de timecode
ltc-track-option = Piste { $track }
ltc-fps = Cadence
ltc-read = Lire le LTC depuis
ltc-read-off = Désactivé
ltc-decoded = Timecode entrant
ltc-no-lock = aucun signal
ltc-note = Le générateur se cale sur l'heure du jour, non-drop. Enregistre sa piste (assignez-la dans les réglages de sortie) ou routez-la vers une sortie pour alimenter du matériel externe. Le lecteur alimente la ligne de timecode de l'overlay de stats et horodate les marqueurs de chapitre.
loudness-on = LUFS { $target }
loudness-off = Norm. désactivée

# --- SoundboardDialog.tsx (CAP-N37) ---
mixer-soundboard = Soundboard
mixer-soundboard-title = Soundboard
soundboard-title = Soundboard
soundboard-add-pad = + Pad
soundboard-stop-all = Tout arrêter
soundboard-edit = Modifier
soundboard-empty = Aucun pad pour l'instant — ajoutez-en un et attribuez-lui un clip audio local.
soundboard-new-pad = Nouveau pad
soundboard-no-clip = Aucun clip
soundboard-audio-files = Fichiers audio
soundboard-name = Nom
soundboard-choose-clip = Choisir un clip…
soundboard-gain = Gain
soundboard-choke = Choke
soundboard-choke-none = Aucun
soundboard-loop = Boucle
soundboard-auto-duck = Auto-ducking
soundboard-tracks = Pistes
soundboard-hotkey = Raccourci
soundboard-hotkey-placeholder = ex. Ctrl+Shift+1
soundboard-remove = Retirer

# --- PluginsDialog.tsx (CAP-N33) ---
mixer-plugins = Plugins
mixer-plugins-title = Plugins audio (CLAP / VST3)
plugins-title = Plugins audio
plugins-scanning = Recherche…
plugins-none = Aucun plugin CLAP ou VST3 trouvé dans les dossiers standard.

# --- StatsDock.tsx (Panel title reuses `stats`) ---
stats-fps = FPS
stats-cpu = CPU
stats-memory = Mémoire
stats-dropped = Perdues
stats-render = Rendu
stats-gpu = GPU
stats-gpu-compositing = composition
stats-gpu-idle = inactif
stats-disk = Disque
stats-disk-free = libre
stats-disk-left = Enr. restant
stats-disk-rate = ≈ { $rate } Mo/s enregistrement
stats-vertical-fps = FPS 9:16
stats-targets-label = Cibles de diffusion
stats-rehearsal-note = Répétition — les cibles publient vers un récepteur local uniquement
stats-timeline-open = Chronologie
timeline-title = Chronologie de la session
timeline-empty = Rien d'enregistré pour l'instant — la chronologie s'enregistre pendant le stream ou l'enregistrement.
timeline-live = EN DIRECT — enregistrement en cours
timeline-fit = Ajuster
timeline-legend-fps = fps
timeline-legend-behind = file de l'encodeur (images de retard)
stats-shared-encode = · encodage partagé
stats-starting = Démarrage du compositeur…

# --- ScenesRail.tsx ---
scenes-title = Scènes
scenes-new-scene-name = Scène
scenes-add = Ajouter une scène
scenes-empty = Connexion au cœur du studio…
scenes-rename = Renommer { $name }
scenes-on-program = Au programme
scenes-preview = Aperçu { $name }
scenes-switch-to = Basculer vers { $name }
scenes-move-up = Monter
scenes-move-up-aria = Monter { $name }
scenes-move-down = Descendre
scenes-move-down-aria = Descendre { $name }
scenes-last-stays = La dernière scène reste
scenes-remove = Retirer cette scène
scenes-remove-aria = Retirer { $name }
scenes-recent-title = Récentes
scenes-recent-clear = Effacer
scenes-recent-clear-confirm = Effacer la liste des scènes récentes ?


# =============================================================
# --- components ---
# =============================================================
# components
# Extracted user-visible strings from ui/src/components/*.tsx:
#   ChannelStrip, LiveButton, RecDot, ReplayControls,
#   PropertiesDialog, AudioFiltersDialog, FiltersDialog, PickerShell.
# (Panel.tsx and NumberField.tsx render only caller-supplied props — no literals.)
# Brand names, technical tokens, and Fluent placeables are preserved verbatim.


# --- ChannelStrip.tsx ---
channelstrip-level = Niveau
channelstrip-monitor-off = Monitoring désactivé
channelstrip-monitor-only = Monitoring seul (pas dans le mix)
channelstrip-monitor-and-output = Monitoring et sortie
channelstrip-status-error = erreur
channelstrip-status-live = en direct
channelstrip-status-waiting-audio = en attente d'audio
channelstrip-status = état : { $state }
channelstrip-status-waiting = en attente
channelstrip-mute = Muet
channelstrip-unmute = Réactiver le son
channelstrip-mute-source = Couper le son de { $name }
channelstrip-unmute-source = Réactiver le son de { $name }
channelstrip-scene-mix-on = Mix par scène ACTIVÉ — cette tranche remplace le mix global pour cette scène (cliquez pour suivre à nouveau le mix global)
channelstrip-scene-mix-off = Mix par scène — donnez à cette tranche son propre fader/coupure pour la scène actuelle
channelstrip-scene-mix-label = Mix par scène pour { $name }
channelstrip-monitor-cycle = { $mode } — cliquez pour changer
channelstrip-monitor-mode = Mode de monitoring de { $name } : { $mode }
channelstrip-audio-filters-title = Filtres audio (débruitage, gate, compresseur…)
channelstrip-audio-filters-label = Filtres audio pour { $name }
channelstrip-advanced-title = Décalage de synchro et raccourcis push-to-talk
channelstrip-advanced-label = Paramètres audio avancés pour { $name }
channelstrip-track-assignment = Affectation de pistes
channelstrip-track = Piste { $n }
channelstrip-track-assigned = Piste { $n } (affectée)
channelstrip-track-label = Piste { $n } pour { $name }
channelstrip-device-error = erreur de périphérique
channelstrip-audio-device-error = erreur de périphérique audio
channelstrip-volume-label = Volume de { $name } en décibels
channelstrip-ptt-hold = Push-to-talk : maintenir { $key }
channelstrip-sync-offset = Décalage de synchro (ms, 0–{ $max } — retarde cet audio)
channelstrip-solo-title = Solo (PFL) — l'écoute n'entend que les tranches en solo ; le mix programme est intact
channelstrip-solo-source = Solo de { $name } (PFL)
channelstrip-pan-label = Balance (double-clic pour réinitialiser)
channelstrip-pan-aria = Balance de { $name }
channelstrip-mono-label = Réduire en mono
channelstrip-automix-label = Auto-mix (partage de gain)
channelstrip-automix-note = Partage de gain : le mixeur maintient stable le niveau combiné de toutes les tranches en auto-mix et le confie à celui qui parle — idéal pour les panels multi-micros et les podcasts. Inactif tant que vous n'avez pas ajouté de tranche.
channelstrip-mix-minus-label = Mix-minus (N−1)
channelstrip-mix-minus-note = Produit un retour sans écho pour cette source — tout le monde dans le programme sauf cette source elle-même. Utilisez-le pour un invité distant afin qu'il n'entende pas sa propre voix retardée.
channelstrip-ptt-hotkey = Raccourci push-to-talk (muet sauf s'il est maintenu)
channelstrip-ptt-placeholder = ex. Ctrl+Maj+T ou F13
channelstrip-ptt-aria = Raccourci push-to-talk
channelstrip-ptm-hotkey = Raccourci push-to-mute (muet tant qu'il est maintenu)
channelstrip-ptm-placeholder = ex. Ctrl+Maj+M
channelstrip-ptm-aria = Raccourci push-to-mute
channelstrip-hotkeys-note = Les raccourcis fonctionnent pendant que d'autres applications ont le focus. Sous Linux/Wayland, les raccourcis globaux peuvent être indisponibles — c'est une limite du compositeur, dit honnêtement.
channelstrip-apply = Appliquer


# --- LiveButton.tsx ---
livebutton-failure-ended = le flux s'est terminé
livebutton-title-live = Terminer le flux — toutes les cibles (un enregistrement en cours continue)
livebutton-title-offline = Passez en direct sur chaque cible activée dans Paramètres → Diffusion
livebutton-end-stream = ■ Terminer le flux
livebutton-aria-reconnecting = Reconnexion
livebutton-aria-live = En direct
livebutton-badge-retry = essai { $n }
livebutton-badge-live = en direct
livebutton-go-live = ⦿ Passer en direct
livebutton-rehearse = Répéter
livebutton-rehearse-record-confirm = Enregistrer aussi cette répétition dans un fichier vidéo ?
livebutton-rehearse-title = Jouer tout le show vers un récepteur local — rien n'est envoyé
livebutton-end-rehearsal = Terminer la répétition
livebutton-title-rehearsing = Une répétition est en cours — rien ne quitte cette machine
livebutton-badge-rehearsal = RÉPÉTITION
livebutton-aria-rehearsal = Répétition en cours
livebutton-rehearsal-banner = Répétition — rien ne quitte cette machine


# --- RecDot.tsx ---
recdot-paused-aria = Enregistrement en pause
recdot-recording-aria = Enregistrement
recdot-tracks-one = { $count } piste audio en enregistrement
recdot-tracks-other = { $count } pistes audio en enregistrement
recdot-paused = en pause


# --- ReplayControls.tsx ---
replaycontrols-saved = Relecture enregistrée — { $name }
replaycontrols-failure-stopped = le tampon s'est arrêté
replaycontrols-title-disarm = Désarmer le tampon de relecture (abandonne l'historique non enregistré)
replaycontrols-title-arm = Armer le tampon de relecture continu — garde les N dernières secondes prêtes à être enregistrées (son propre encodage léger ; le flux et l'enregistrement sont intacts)
replaycontrols-replay-seconds = ⟲ Relecture { $seconds } s
replaycontrols-arm = ⟲ Armer le tampon de relecture
replaycontrols-save-title = Enregistrer les N dernières secondes dans le dossier des enregistrements (aussi via le raccourci Enregistrer la relecture)
replaycontrols-save = ⤓ Enregistrer


# --- PropertiesDialog.tsx ---
properties-title = Propriétés — { $name }
properties-name = Nom
properties-cancel = Annuler
properties-apply = Appliquer
properties-youtube = YouTube — URL de chaîne / vidéo (watch) / live_chat (sans clé, sans connexion, jamais)
properties-twitch = Twitch — nom de la chaîne (anonyme)
properties-kick = Kick — identifiant (slug) de la chaîne (point d'accès public)
properties-width-px = Largeur (px)
properties-lines = Lignes
properties-font-px = Police (px)
properties-images = Fichiers image (un chemin par ligne, affichés dans l'ordre)
properties-per-slide = Par diapo (ms)
properties-crossfade = Fondu enchaîné (ms, 0 = coupe)
properties-loop-slideshow = Boucle (désactivé = garder la dernière diapo)
properties-shuffle = Mélanger à chaque cycle
properties-nested-scene = Scène que cette source compose (une scène qui contient déjà celle-ci est rejetée)
properties-portal-note = Le portail ScreenCast de Wayland choisit l'écran ou la fenêtre dans la boîte de dialogue système chaque fois que cette source démarre — il n'y a rien à configurer ici, par conception.
properties-appaudio-capturing = Capture de l'audio de { $exe }
properties-appaudio-exe-fallback = une application
properties-appaudio-pid = · pid { $pid }
properties-appaudio-note = Ré-ajoutez la source pour cibler une autre application (un identifiant de processus change quand l'application redémarre).
properties-image-file = Fichier image
properties-media-file = Fichier multimédia (mp4, mkv, webm, mov, .frec ou une image)
properties-media-loop = Boucle (redémarrer depuis le début à la fin)
properties-media-hwdecode = Décodage matériel (revient au logiciel de lui-même)
properties-media-note = .frec se lit via le codec propriétaire freally-video — rien à télécharger. Les autres formats vidéo se décodent via le composant FFmpeg à la demande. L'audio du fichier obtient sa propre tranche de mixeur ; le décalage de synchro de la tranche affine l'alignement A/V. Un clip sans audio laisse sa tranche silencieuse.
properties-color = Couleur
properties-width = Largeur
properties-height = Hauteur
properties-testtone-note = Une sinusoïde continue à 1 kHz à −20 dBFS. Le niveau et la coupure se règlent sur sa tranche de mixage ; rien d'autre à configurer.
properties-timer-format = Format de l'heure (strftime)
properties-timer-format-note = p. ex. %H:%M:%S (par défaut), %I:%M %p, %A %H:%M — un motif invalide retombe sur %H:%M:%S.
properties-timer-utc = Décalage UTC (minutes)
properties-timer-utc-placeholder = heure locale
properties-timer-duration = Durée (secondes)
properties-timer-clock = Compte à rebours jusqu'à une heure
properties-timer-end = À zéro
properties-timer-end-none = Ne rien faire
properties-timer-end-flash = Faire clignoter le minuteur
properties-timer-end-switch = Changer de scène
properties-timer-end-scene = Scène
properties-timer-size = Taille (px)
properties-timer-start = Démarrer
properties-timer-pause = Pause
properties-timer-reset = Réinitialiser
properties-text-file = Lire depuis un fichier (chemin ; vide = utiliser le texte ci-dessus)
properties-text-binding = Interpréter comme
properties-text-binding-whole = Fichier entier
properties-text-binding-csv = Cellule CSV
properties-text-binding-json = Pointeur JSON
properties-text-csv-row = Ligne
properties-text-csv-column = Colonne
properties-text-csv-column-placeholder = nom ou numéro
properties-text-json-pointer = Pointeur
properties-text-file-note = Le fichier est relu dans la demi-seconde qui suit un changement. Les écritures atomiques (temp + renommage) sont tolérées : la dernière bonne valeur reste affichée pendant l'échange.
avsync-title = Calibrage de synchro A/V
avsync-intro = Diffusez le motif flash + bip intégré sur votre écran et vos enceintes, capturez-le avec la caméra et le micro à aligner : l'atelier mesure l'écart. La boucle passe par l'écran et les enceintes, leurs petites latences sont donc incluses.
avsync-video-label = Caméra (source vidéo)
avsync-audio-label = Microphone (source audio)
avsync-pick = Choisir une source…
avsync-no-video = Ajoutez d'abord la caméra comme source — l'atelier mesure des sources, pas des périphériques bruts.
avsync-no-audio = Ajoutez d'abord le microphone comme source audio.
avsync-projector = Programme en plein écran sur
avsync-projector-open = Ouvrir le projecteur
avsync-projector-window-title = Programme — synchro A/V
avsync-start-note = Le démarrage ajoute temporairement une source « Motif de synchro A/V » au-dessus de la scène et joue le bip sur le périphérique d'écoute. Tout est retiré à la fin.
avsync-manual = Décalage de synchro (ms, manuel)
avsync-start = Lancer le calibrage
avsync-measuring = Mesure d'environ 12 secondes — pointez la caméra vers le programme clignotant et gardez la pièce calme…
avsync-flash-seen = La caméra voit le flash
avsync-flash-waiting = En attente que la caméra voie le flash…
avsync-beep-heard = Le micro entend le bip
avsync-beep-waiting = En attente que le micro entende le bip…
avsync-cancel = Annuler
avsync-result-offset = La vidéo arrive { $offset } ms après l'audio.
avsync-result-detail = Mesuré sur { $cycles } cycles, ±{ $jitter } ms.
avsync-negative = L'audio arrive déjà après la vidéo. Retarder l'audio ne corrige pas ce sens — si une autre tranche porte le son de cette caméra, baissez-y son décalage.
avsync-over-cap = L'écart mesuré dépasse le plafond de { $max } ms. Un tel écart signifie souvent une mauvaise source — vérifiez la chaîne et remesurez.
avsync-applied = Appliqué — le décalage du micro est maintenant de { $offset } ms.
avsync-apply = Appliquer { $offset } ms au microphone
avsync-again = Remesurer
avsync-close = Fermer
avsync-error-noFlash = La caméra n'a jamais vu le flash. Pointez-la vers le programme clignotant (le plein écran aide), vérifiez que la source est active, puis remesurez.
avsync-error-noBeep = Le micro n'a jamais entendu le bip. Vérifiez que le périphérique d'écoute est audible et que le micro est actif (pas bloqué en appuyer-pour-parler), puis remesurez.
avsync-error-tooFewCycles = Pas assez de cycles flash/bip propres. Gardez le motif bien visible et audible pendant toute la mesure.
avsync-error-notThePattern = Ce qui a été vu ou entendu ne se répète pas au rythme du motif — sans doute la lumière ou le bruit de la pièce, pas le signal de test.
avsync-error-unstable = Les cycles divergent trop pour donner un seul chiffre. Stabilisez la caméra, réduisez le bruit et remesurez.
hotkey-audit-title = Carte des raccourcis
hotkey-audit-search = Recherche
hotkey-audit-filter = Fonction
hotkey-audit-filter-all = Toutes les fonctions
hotkey-audit-col-key = Touche
hotkey-audit-col-action = Action
hotkey-audit-col-where = Où
hotkey-audit-col-status = État
hotkey-audit-ok = OK
hotkey-audit-shared = Partagée par { $count } affectations
hotkey-audit-unregistered = Non enregistrée auprès de l'OS (prise ailleurs ou indisponible)
hotkey-audit-invalid = Raccourci invalide
hotkey-audit-empty = Aucun raccourci pour l'instant — affectez-les dans Réglages → Raccourcis ou sur une tranche du mixeur.
hotkey-audit-export = Exporter l'antisèche
hotkey-audit-exported = Enregistré dans { $path }
hotkey-audit-note = Affectez et modifiez les touches dans Réglages → Raccourcis (actions globales) et sur chaque tranche du mixeur (appuyer-pour-parler / couper) ; ce tableau les audite et les documente.
hotkey-audit-action-record = Basculer l'enregistrement
hotkey-audit-action-go-live = Basculer la diffusion
hotkey-audit-action-transition = Exécuter la transition
hotkey-audit-action-save-replay = Sauver le replay
hotkey-audit-action-add-marker = Ajouter un marqueur
hotkey-audit-action-still = Capturer une image
hotkey-audit-action-panic = Écran de panique
hotkey-audit-action-timer-toggle = Démarrer/pauser tous les minuteurs
hotkey-audit-action-timer-reset = Réinitialiser tous les minuteurs
hotkey-audit-action-ptt = Appuyer pour parler
hotkey-audit-action-ptm = Appuyer pour couper
hotkey-audit-feature-recording = Enregistrement
hotkey-audit-feature-streaming = Diffusion
hotkey-audit-feature-studio = Mode studio
hotkey-audit-feature-replay = Replay
hotkey-audit-feature-markers = Marqueurs
hotkey-audit-feature-stills = Images fixes
hotkey-audit-feature-panic = Panique
hotkey-audit-feature-timers = Minuteurs
hotkey-audit-feature-audio = Audio (par source)
properties-text = Texte
properties-font-family = Famille de police (système ; vide = par défaut)
properties-size-px = Taille (px)
properties-text-color = Couleur du texte
properties-align = Alignement
properties-align-left = gauche
properties-align-center = centre
properties-align-right = droite
properties-line-spacing = Interligne
properties-wrap-width = Largeur de retour à la ligne (px ; 0 = désactivé)
properties-force-rtl = Forcer le sens de droite à gauche
properties-text-note = Le rendu utilise un vrai façonnage (liaisons arabes, ligatures) et l'ordre de ligne bidi. La famille Noto Sans intégrée (arabe/hébreu inclus) est celle par défaut ; les familles système fonctionnent aussi. Le CJK utilise les polices système pour l'instant.
properties-repick-capturing = Capture : { $label }
properties-repick-looking = Recherche de sources…
properties-repick-none-displays = Aucun écran trouvé à re-sélectionner.
properties-repick-none-windows = Aucune fenêtre trouvée à re-sélectionner.
properties-repick-again = Re-sélectionner :
properties-device = Périphérique
properties-video-current-device = (périphérique actuel)
properties-format = Format
properties-format-auto-loading = Auto (chargement des formats…)
properties-deinterlace = Désentrelacement
properties-deinterlace-off = Désactivé
properties-deinterlace-discard = Rejet (doubler les lignes d'un champ)
properties-deinterlace-bob = Bob (alterner les champs)
properties-deinterlace-linear = Linéaire (interpoler)
properties-deinterlace-blend = Fusion (moyenner les champs)
properties-deinterlace-adaptive = Adaptatif au mouvement (classe yadif)
properties-field-order = Ordre des trames
properties-field-order-top = Trame haute d'abord
properties-field-order-bottom = Trame basse d'abord
properties-deinterlace-note = Pour les flux entrelacés des cartes d'acquisition. CPU pur, identique sur chaque OS ; le changer redémarre le périphérique (comme un changement de format).
camera-controls-title = Réglages caméra
camera-controls-refresh = Actualiser
camera-controls-reset = Réinitialiser le profil
camera-controls-empty = Aucun réglage pour l'instant — le périphérique doit diffuser (ajoutez-le d'abord à une scène), et certains backends n'en exposent aucun (macOS notamment). C'est l'état honnête par OS.
camera-controls-note = Les changements s'appliquent en direct et s'enregistrent dans le profil du périphérique, réappliqué au rebranchement et au redémarrage.
camera-control-brightness = Luminosité
camera-control-contrast = Contraste
camera-control-hue = Teinte
camera-control-saturation = Saturation
camera-control-sharpness = Netteté
camera-control-gamma = Gamma
camera-control-white-balance = Balance des blancs
camera-control-backlight = Compensation de contre-jour
camera-control-gain = Gain
camera-control-pan = Panoramique
camera-control-tilt = Inclinaison
camera-control-zoom = Zoom
camera-control-exposure = Exposition
camera-control-iris = Iris
camera-control-focus = Mise au point
properties-format-auto = Auto (résolution la plus élevée)
properties-audio-capture-of = Capturer l'audio de
properties-audio-default-output = Sortie par défaut (ce que vous entendez)
properties-audio-default-input = Entrée par défaut
properties-audio-default-suffix = (par défaut)
properties-audio-current-device = (périphérique actuel : { $id })


# --- AudioFiltersDialog.tsx ---
audiofilters-name-gain = Gain
audiofilters-name-noise-gate = Noise Gate
audiofilters-name-compressor = Compresseur
audiofilters-name-limiter = Limiteur
audiofilters-name-eq = Égaliseur 3 bandes
audiofilters-name-denoise = Débruitage
audiofilters-name-ducking = Ducking
audiofilters-name-parametric-eq = Égaliseur paramétrique
audiofilters-name-de-esser = Dé-esseur
audiofilters-name-rumble-guard = Filtre anti-rumble
# --- Voice-chain presets (CAP-N39) ---
audiofilters-voice-preset = Préréglage
audiofilters-voice-preset-pick = Préréglage voix…
audiofilters-voice-broadcast = Voix broadcast
audiofilters-voice-podcast = Voix podcast
audiofilters-voice-clean = Voix nette
audiofilters-voice-none = Vider la chaîne
# --- De-esser + rumble guard params (CAP-N36) ---
audiofilters-deesser-freq = Fréquence de sibilance (Hz)
audiofilters-deesser-amount = Réduction max (dB)
audiofilters-rumble-freq = Coupe-bas (Hz)
audiofilters-title = Filtres audio — { $name }

# --- ParametricEqEditor.tsx (CAP-N35) ---
eq-graph-aria = Courbe de réponse de l'égaliseur paramétrique avec spectre en direct
eq-band-type = Type
eq-freq = Hz
eq-gain = dB
eq-q = Q
eq-add-band = + Bande
eq-remove-band = Supprimer la bande
eq-type-bell = Cloche
eq-type-lowShelf = Plateau bas
eq-type-highShelf = Plateau haut
eq-type-notch = Notch
eq-type-highPass = Passe-haut
eq-type-lowPass = Passe-bas
audiofilters-chain-header = Chaîne de filtres (le premier s'exécute en premier, avant le fader)
audiofilters-add = + Ajouter un filtre
audiofilters-add-menu = Ajouter un filtre audio
audiofilters-empty = Aucun filtre pour l'instant — débruitez un micro (DSP classique, sans IA), appliquez un gate à la pièce, maîtrisez les crêtes avec le compresseur ou faites du ducking sur la musique sous votre voix.
audiofilters-enable = Activer { $name }
audiofilters-run-earlier = Exécuter plus tôt
audiofilters-move-up = Monter { $name }
audiofilters-run-later = Exécuter plus tard
audiofilters-move-down = Descendre { $name }
audiofilters-remove-title = Retirer le filtre
audiofilters-remove = Retirer { $name }
audiofilters-gain-db = Gain (dB)
audiofilters-open-db = Ouverture à (dB)
audiofilters-close-db = Fermeture à (dB)
audiofilters-attack-ms = Attaque (ms)
audiofilters-hold-ms = Maintien (ms)
audiofilters-release-ms = Relâchement (ms)
audiofilters-ratio = Ratio (:1)
audiofilters-threshold-db = Seuil (dB)
audiofilters-output-gain-db = Gain de sortie (dB)
audiofilters-ceiling-db = Plafond (dB)
audiofilters-low-db = Basses (dB)
audiofilters-mid-db = Médiums (dB)
audiofilters-high-db = Aigus (dB)
audiofilters-strength = Intensité
audiofilters-denoise-note = Suppression spectrale DSP classique propriétaire — le bruit constant (ventilateurs, souffle) baisse tandis que la voix passe. Sans IA, sans modèles, conformément à la charte.
audiofilters-duck-under = Atténuer sous
audiofilters-ducking-trigger = Source déclencheuse du ducking
audiofilters-pick-trigger = (choisissez un déclencheur — ex. votre micro)
audiofilters-trigger-at-db = Déclencher à (dB)
audiofilters-duck-by-db = Atténuer de (dB)


# --- FiltersDialog.tsx ---
filters-name-chroma-key = Incrustation chroma
filters-name-color-key = Incrustation couleur
filters-name-luma-key = Incrustation luma
filters-name-render-delay = Délai de rendu
filters-name-color-correction = Correction des couleurs
filters-name-lut = Appliquer un LUT
filters-name-blur = Flou
filters-name-mask = Masque d'image
filters-name-sharpen = Netteté
filters-name-scroll = Défilement
filters-name-perspective = Perspective
filters-name-fade-loop = Boucle de fondu
filters-name-crop = Rognage
filters-title = Filtres — { $name }
filters-blend-mode = Mode de fusion
filters-chain-header = Chaîne de filtres (le premier s'exécute en premier)
filters-add = + Ajouter un filtre
filters-add-menu = Ajouter un filtre
filters-empty = Aucun filtre pour l'instant — incrustez une webcam en chroma, corrigez les couleurs d'une capture ou faites défiler un bandeau.
filters-enable = Activer { $name }
filters-run-earlier = Exécuter plus tôt
filters-move-up = Monter { $name }
filters-run-later = Exécuter plus tard
filters-move-down = Descendre { $name }
filters-remove-title = Retirer le filtre
filters-remove = Retirer { $name }
filters-key-color-rgb = Couleur clé (n'importe quelle couleur, distance RGB)
filters-similarity = Similarité
filters-smoothness = Lissage
filters-luma-min = Luma min (exclut les tons plus sombres)
filters-luma-max = Luma max (exclut les tons plus clairs)
filters-delay = Délai (ms — vidéo uniquement, ex. pour synchroniser avec l'audio ; plafonné à 500)
filters-key-color = Couleur clé
filters-spill = Débordement
filters-gamma = Gamma
filters-brightness = Luminosité
filters-contrast = Contraste
filters-saturation = Saturation
filters-hue-shift = Décalage de teinte
filters-opacity = Opacité
filters-cube-file = Fichier .cube
filters-amount = Quantité
filters-radius = Rayon
filters-name-shader = Shader (WGSL)
filters-shader-gallery = Galerie
filters-shader-gallery-pick = Charger un préréglage…
filters-shader-gallery-grayscale = Niveaux de gris
filters-shader-gallery-invert = Inverser
filters-shader-gallery-scanlines = Lignes de balayage
filters-shader-gallery-vignette = Vignettage
filters-shader-source = Source du shader (WGSL)
filters-shader-hint = Écrivez un effect(uv, color, p, texel, time) en WGSL qui renvoie un vec4. Annotez les paramètres avec // @param name min max default pour créer des curseurs. Un shader invalide est ignoré — la source s'affiche sans filtre jusqu'à ce qu'il compile.
filters-name-bezier-mask = Masque Bézier
filters-mask-editor-hint = Faites glisser un point pour le déplacer, double-cliquez pour en ajouter un, clic droit sur un point pour le supprimer.
filters-mask-shape = Forme
filters-mask-shape-pick = Préréglage…
filters-mask-shape-rectangle = Rectangle
filters-mask-shape-diamond = Losange
filters-mask-shape-hexagon = Hexagone
filters-mask-shape-circle = Cercle
filters-mask-feather = Contour progressif
filters-mask-export-wipe = Exporter comme volet…
filters-mask-image = Image de masque
filters-mask-mode = Mode
filters-mask-alpha = alpha
filters-mask-luma = luma
filters-mask-invert = inverser
filters-speed-x = Vitesse X (px/s)
filters-speed-y = Vitesse Y (px/s)
filters-tilt = Inclinaison
filters-far-fade = Fondu du bord lointain
filters-fade-in-s = Fondu d'entrée (s)
filters-visible-s = Visible (s)
filters-fade-out-s = Fondu de sortie (s)
filters-hidden-s = Masqué (s)
filters-crop-left = gauche
filters-crop-top = haut
filters-crop-right = droite
filters-crop-bottom = bas
filters-crop-aria = rogner { $side }


# --- PickerShell.tsx ---
pickershell-refresh-aria = Actualiser
pickershell-refresh-title = Actualiser la liste
pickershell-close = Fermer


# =============================================================
# --- dialogs ---
# =============================================================
# dialogs
# Extracted user-visible strings from the dialog panels:
#   BugReport, Updates, Models, Recordings, OpenedFrec,
#   VerticalCanvasDialog, EulaGate.
# Brand names, technical tokens, and Fluent placeables are preserved verbatim.


# --- BugReport.tsx ---
bugreport-title = Signaler un bug
bugreport-intro = Les rapports sont anonymes et sur adhésion — rien n'est envoyé automatiquement. Vous relirez le texte exact ci-dessous, puis vous le soumettrez via un ticket GitHub pré-rempli ou votre application de messagerie. Aucune donnée personnelle (votre chemin personnel et votre nom d'utilisateur sont masqués) ; aucun compte, aucun serveur.
bugreport-picture-ready = Une image de cette fenêtre est dans votre presse-papiers. Une fois l'issue ou l'e-mail ouvert, appuyez sur Ctrl+V (Cmd+V sur un Mac) dans son texte pour l'ajouter.
bugreport-crash-notice = Freally Capture s'est fermé inopinément lors d'une exécution précédente — les détails anonymes du plantage sont inclus ci-dessous. Les signaler aide à corriger rapidement.
bugreport-description-label = Que faisiez-vous quand c'est arrivé ? (facultatif)
bugreport-description-placeholder = ex. l'aperçu s'est figé quand j'ai ajouté une deuxième webcam
bugreport-include-crash = Inclure les détails anonymes du plantage de la dernière exécution
bugreport-preview-label = Exactement ce qui sera envoyé
bugreport-open-github = Ouvrir un ticket GitHub
bugreport-gmail-title = Ouvre la fenêtre de rédaction de Gmail dans votre navigateur, pré-remplie. Déconnecté ? Google affiche d'abord son écran de connexion.
bugreport-compose-gmail = Rédiger dans Gmail
bugreport-email-title = Ouvre un brouillon dans l'application de messagerie par défaut de ce PC (Outlook, Thunderbird, Mail…)
bugreport-send-email = Envoyer un e-mail
bugreport-copied = Copié ✓
bugreport-copy-report = Copier le rapport
bugreport-dismiss-crash = Ignorer le plantage
bugreport-copy-failed = copie impossible — sélectionnez le texte et copiez-le manuellement
# Composed report preview rendered into the <pre> block
bugreport-preview-what-happened = CE QUI S'EST PASSÉ
bugreport-preview-no-description = (aucune description fournie)
bugreport-preview-diagnostics = DIAGNOSTICS ANONYMES (aucune donnée personnelle)
bugreport-preview-from = De : Freally Capture
bugreport-preview-crash-excerpt = --- extrait du plantage ---


# --- Updates.tsx ---
updates-title = Mise à jour du logiciel
updates-checking = Recherche de mises à jour…
updates-uptodate = Vous avez la dernière version.
updates-check-again = Vérifier à nouveau
updates-available = La version { $version } est disponible
updates-current-version = (vous avez { $current })
updates-release-notes-label = Version { $version } — Notes de version
updates-confirm = Voulez-vous mettre à jour maintenant ? Le téléchargement est vérifié avec la clé de signature intégrée avant d'être appliqué. Freally Capture se ferme, l'installateur s'exécute et la nouvelle version se rouvre d'elle-même.
updates-yes-update-now = Oui, mettre à jour maintenant
updates-no-not-now = Non, pas maintenant
updates-downloading = Téléchargement de { $version }…
updates-starting = démarrage…
updates-installed = Mise à jour installée.
updates-restart-now = Redémarrer maintenant
updates-restart-later = Redémarrer plus tard
updates-try-again = Réessayer


# --- Models.tsx ---
models-title = Composants
models-ffmpeg-heading = FFmpeg — codecs de diffusion
models-badge-third-party = Tiers · non intégré
models-ffmpeg-desc = Le moteur propre à Freally Capture enregistre le freally-video (.frec) sans perte, sans rien de plus. Enregistrer les formats de diffusion attendus par les plateformes et les lecteurs — H.264/AAC (et HEVC/AV1) en mp4/mkv/mov/webm — utilise FFmpeg, un outil distinct que cette application ne fournit jamais : ces codecs sont grevés de brevets, il reste donc optionnel et clairement étiqueté. Il est téléchargé à la demande depuis la version épinglée ci-dessous, vérifié par SHA-256 avant la première utilisation, mis en cache par utilisateur et piloté comme un processus distinct. Sa licence (LGPL/GPL) est la sienne — voir THIRD-PARTY-NOTICES.
models-checking = Vérification…
models-ffmpeg-not-installed = Non installé. Disponible : FFmpeg { $version } depuis { $source } (téléchargement de { $size }).
models-ffmpeg-none-pinned = Aucune version de FFmpeg n'est encore épinglée pour cette plateforme — l'enregistrement en codecs de diffusion est indisponible ici. L'enregistrement freally-video sans perte n'est pas affecté.
models-ffmpeg-download-verify = Télécharger et vérifier ({ $size })
models-downloading = Téléchargement…
models-download-of = sur
models-cancel = Annuler
models-ffmpeg-verifying = Vérification du téléchargement avec le SHA-256 épinglé…
models-ffmpeg-extracting = Décompression…
models-ffmpeg-ready = Installé et vérifié — { $version }
models-remove = Retirer
models-ffmpeg-retry = Réessayer le téléchargement
models-network-note = Le téléchargement est la seule action réseau de ce panneau et ne démarre jamais de lui-même. Une somme de contrôle erronée annule l'installation — l'application refuse d'exécuter des octets qu'elle ne peut garantir.
models-cef-heading = Runtime de source navigateur — Chromium (CEF)
models-cef-desc = Les sources navigateur affichent des pages web (alertes, widgets, overlays) via Chromium Embedded Framework — un runtime d'environ 100 Mo que cette application ne fournit jamais. Il se télécharge à la demande depuis l'index de builds CEF officiel, est vérifié avec le SHA-1 de cet index avant toute décompression, et est mis en cache par utilisateur. La source navigateur qui s'affiche via lui arrive avec sa propre étape ; ceci installe le runtime dont elle a besoin.
models-cef-download-install = Télécharger et installer
models-cef-unsupported = CEF ne publie aucune build pour cette plateforme — les sources navigateur sont indisponibles ici.
models-cef-resolving = Résolution de la dernière build stable…
models-cef-verifying = Vérification du téléchargement avec le SHA-1 de l'index…
models-cef-extracting = Décompression du runtime…
models-cef-ready = Installé — CEF { $version }.
models-cef-retry = Réessayer
models-integrations-heading = Intégrations optionnelles
models-badge-never-bundled = Jamais intégré
models-ndi-detected = Détecté
models-ndi-not-installed = Non installé
models-vst-available = Disponible
models-vst-not-available = Non disponible


# --- Recordings.tsx ---
recordings-title = Enregistrements
recordings-loading = Lecture du dossier…
recordings-empty = Aucun enregistrement pour l'instant — Démarrer l'enregistrement écrit dans le dossier défini dans Sortie.
recordings-frec-label = sans perte propriétaire (freally-video)
recordings-remux-title = Réencapsuler en mp4 — copie du flux, sans réencodage, sans changement de qualité (nécessite le composant FFmpeg)
recordings-trim = Rogner
recordings-trim-title = Découpe un extrait de cet enregistrement — les coupes alignées sur les images clés s'exportent sans réencodage
recordings-verify = Vérifier
recordings-verify-title = Vérifie l'intégrité du fichier — structure du conteneur, continuité, entrelacement A/V, durée
recordings-verifying = Vérification…
verify-dismiss = Fermer
verify-verdict-pass = { $name } — intégrité OK
verify-verdict-warn = { $name } — vérifié avec des avertissements
verify-verdict-fail = { $name } — problèmes détectés
verify-container = Conteneur
verify-video-continuity = Continuité vidéo
verify-audio-continuity = Continuité audio
verify-av-interleave = Entrelacement A/V
verify-duration = Durée
recordings-alpha-label = alpha
recordings-prores-title = Exporter un master .mov ProRes 4444 préservant l'alpha (pour le montage)
recordings-qtrle-title = Exporter un .mov QuickTime Animation préservant l'alpha (compatibilité maximale)
trim-title = Rogner — { $name }
trim-loading = Lecture du fichier…
trim-preview-alt = Image d'aperçu
trim-position = Position de lecture
trim-step-second-back = Reculer d'une seconde
trim-step-frame-back = Reculer d'une image
trim-step-frame-forward = Avancer d'une image
trim-step-second-forward = Avancer d'une seconde
trim-snap = Image clé
trim-snap-title = Caler sur l'image clé la plus proche — une coupe à cet endroit s'exporte sans réencodage
trim-set-in = Point d'entrée
trim-set-out = Point de sortie
trim-range-invalid = Le point de sortie doit venir après le point d'entrée.
trim-copy-badge = ✓ Export sans réencodage — le point d'entrée tombe sur une image clé.
trim-reencode-badge = Sera réencodé : le point d'entrée est entre deux images clés (utilisez « Image clé » pour une coupe sans perte).
trim-export = Exporter l'extrait
trim-export-916 = 9:16
trim-export-916-title = Exporter en vertical recadré (recadrage centré à la taille du canevas vertical) — réencode toujours
recordings-remuxing = Remux…
recordings-remux-to-mp4 = Remux vers MP4
recordings-export-mp4-title = Décoder le .frec propriétaire et réencoder en MP4 (H.264/AAC) pour qu'il se lise dans n'importe quel lecteur — nécessite le composant FFmpeg
recordings-exporting = Exportation…
recordings-export-mp4 = Exporter → MP4
recordings-export-mkv-title = Décoder le .frec propriétaire et réencoder en MKV pour qu'il se lise dans n'importe quel lecteur
recordings-starting = démarrage…
recordings-frames = { $done } / { $total } images
recordings-cancel = Annuler
recordings-export-cancelled = Exportation annulée.
recordings-exported-to = Exporté vers { $path }
recordings-remuxed-to = Remuxé vers { $path }
recordings-normalize = Normaliser
recordings-normalizing = Normalisation…
recordings-normalize-title = Normaliser le loudness vers la cible (écrit une copie)
recordings-normalized-to = Normalisé vers { $path }

# --- Audio-only recording (CAP-N38) ---
audiorec-title = Audio uniquement
audiorec-format = Format d'enregistrement audio
audiorec-format-wav = WAV
audiorec-format-flac = FLAC
audiorec-format-opus = Opus
audiorec-start = Enregistrer l'audio
audiorec-stop = Arrêter
audiorec-pause = Pause
audiorec-resume = Reprendre
audiorec-recording = REC { $sec }s
audiorec-saved = { $count } fichier(s) de piste enregistré(s)


# --- OpenedFrec.tsx ---
openfrec-title = Ouvrir un enregistrement .frec
openfrec-desc = Freally Capture enregistre le format sans perte propriétaire .frec — il ne le lit pas. Freally Player lira le .frec directement à sa sortie. Pour l'instant, exportez-le en MP4/MKV et il se lit dans n'importe quel lecteur (VLC, le lecteur de votre OS, n'importe lequel).
openfrec-exported-to = Exporté vers { $path }
openfrec-exporting = Exportation…
openfrec-starting = démarrage…
openfrec-export-mp4 = Exporter → MP4
openfrec-export-mkv = Exporter → MKV


# --- VerticalCanvasDialog.tsx ---
vertical-title = Canevas vertical (9:16)
vertical-enable = Activer le second canevas — enregistrable et diffusable indépendamment du programme
vertical-scene-label = Scène que ce canevas compose
vertical-width = Largeur
vertical-height = Hauteur
vertical-preview-alt = Aperçu du canevas vertical
vertical-note = Les positions des éléments sont exactes au pixel entre les canevas : sélectionnez cette scène dans le rail Scènes pour la disposer tandis que cet aperçu montre le résultat vertical. Les cibles de diffusion choisissent ce canevas dans ⦿ Diffuser… ; Paramètres → Sortie peut l'enregistrer à côté du fichier principal.
vertical-close = Fermer


# --- EulaGate.tsx ---
eula-title = Freally Capture — Contrat de licence
eula-version = v{ $version }
eula-intro = Veuillez lire et accepter ce contrat pour utiliser Freally Capture. En bref : c'est un outil neutre, et vous êtes seul responsable de ce que vous capturez, enregistrez et diffusez — et de détenir les droits correspondants.
eula-thanks = Merci d'avoir lu.
eula-scroll-hint = Faites défiler jusqu'à la fin pour continuer.
eula-decline = Refuser et quitter
eula-agree = J'accepte


# =============================================================
# --- settings ---
# =============================================================
# settings

# --- SettingsOutput.tsx ---
output-title = Sortie
output-loading = Les paramètres sont encore en cours de chargement…
output-container-frec = freally-video (.frec) — sans perte, propriétaire, rien à télécharger
output-container-mkv = MKV — tolérant aux plantages ; remux vers mp4 plus tard
output-container-mp4 = MP4 — se lit partout
output-container-mov = MOV
output-container-webm = WebM (AV1 + Opus)
output-preset-lossless-label = Sans perte
output-preset-lossless-title = Le codec propriétaire freally-video — au bit près, sans téléchargement
output-preset-high-label = Haute qualité
output-preset-high-title = MP4, meilleur encodeur détecté, CQ 16 quasi sans perte, préréglage Qualité
output-preset-balanced-label = Équilibré
output-preset-balanced-title = MKV, meilleur encodeur détecté, CQ 23, préréglage Équilibré
output-recording-format = Format d'enregistrement
output-ffmpeg-warning = Ce format nécessite le composant FFmpeg (codecs de diffusion — non intégré). Le .frec sans perte n'a besoin de rien.
output-install = Installer…
output-recordings-folder = Dossier des enregistrements
output-folder-placeholder = Dossier Vidéos de l'OS
output-filename-prefix = Préfixe de nom de fichier
output-recording-template = Nom de fichier des enregistrements
output-replay-template = Nom de fichier des relectures
output-still-template = Nom de fichier des images
output-template-tokens = Jetons : {"{prefix}"}, {"{date}"}, {"{time}"}, {"{scene}"}, {"{profile}"}, {"{canvas}"}, {"{marker-count}"}, {"{counter}"}
output-replay-folder = Dossier des relectures
output-still-folder = Dossier des images
output-same-folder-placeholder = Dossier des enregistrements
output-frame-rate = Fréquence d'images
output-fps-option = { $fps } fps
output-split-every = Découper tous les (minutes, 0 = désactivé)
output-output-width = Largeur de sortie (0 = canevas ; formats de diffusion uniquement)
output-output-height = Hauteur de sortie (0 = canevas)
output-record-vertical = Enregistrer aussi le canevas vertical (un fichier parallèle « … (vertical) » ; nécessite le canevas 9:16 activé)
output-audio-tracks = Pistes audio
output-recorded-tracks-group = Pistes enregistrées
output-track-last-one = Au moins une piste doit être enregistrée
output-record-track-on = Enregistrer la piste { $index } : activé
output-record-track-off = Enregistrer la piste { $index } : désactivé
output-encoder-heading = Encodeur
output-video-encoder = Encodeur vidéo
output-encoder-auto = Auto — meilleur détecté (H.264)
output-encoder-unavailable = — indisponible ici
output-preset = Préréglage
output-preset-quality = Qualité
bench-open = Lancer le benchmark d'encodeurs…
bench-title = Benchmark d'encodeurs
bench-intro = Exécute de courtes échelles d'encodage mesurées (chaque encodeur détecté × préréglage × résolution) sur cette machine — environ une minute, entièrement hors ligne, rien ne quitte l'ordinateur. Les échecs sont listés, jamais cachés. Arrêtez d'abord tout stream ou enregistrement.
bench-start = Démarrer le benchmark
bench-rerun = Relancer
bench-running = Mesure… { $done } / { $total }
bench-cancel = Annuler
bench-col-encoder = Encodeur
bench-col-preset = Préréglage
bench-col-rung = Palier
bench-col-achieved = fps
bench-col-headroom = Marge
bench-failed = échec
bench-rec-title = Recommandation (mesurée)
bench-rec-body = { $encoder } en { $preset }, { $width }×{ $height } @ { $fps } fps — mesuré { $headroom }× temps réel. Bitrate de stream suggéré : { $bitrate } kbps.
bench-rec-none = Rien ne tient le temps réel sur cette machine — baissez la résolution du canevas ou les fps et relancez.
bench-apply = Appliquer aux réglages d'enregistrement
bench-applied = Appliqué ✓
output-preset-balanced-option = Équilibré
output-preset-performance = Performance
output-rate-control = Contrôle du débit
output-rc-cqp = CQP (qualité constante)
output-rc-cbr = CBR (débit constant)
output-rc-vbr = VBR (débit variable)
output-cq = CQ (0–51, plus bas = meilleur)
output-bitrate = Débit (kbps)
output-keyframe = Intervalle d'image clé (s)
output-audio-bitrate = Débit audio (kbps / piste)
output-iso-heading = Enregistrement ISO
output-iso-explainer = Enregistre les sources sélectionnées « propres », chacune dans son propre fichier à côté du programme — avant composition, à la taille et à la cadence du canevas, pour que chaque fichier tombe aligné sur la timeline de montage. Deux pistes passent bien sur un GPU de milieu de gamme ; chaque piste supplémentaire coûte un rendu et un encodage de plus.
output-iso-none = Aucune source dans la collection pour l'instant.
output-iso-source-on = « { $name } » est enregistrée dans son propre fichier ISO — cliquer pour arrêter
output-iso-source-off = Enregistrer « { $name } » dans son propre fichier ISO
output-iso-post-filter = Enregistrer avec les filtres de la source (post-filtre) ; décoché, la source brute est enregistrée
output-iso-format = Format ISO
output-iso-encoder = Encodeur vidéo ISO
output-alpha-frec = Enregistrer avec transparence (alpha) — le programme sur fond transparent
output-auto-export = Enregistrer aussi un MP4 partageable à côté du master
output-auto-export-title = Quand un enregistrement .frec se finalise, un export en arrière-plan écrit à côté une copie MP4 lisible d'un double clic (visible dans la file d'arrière-plan). Le master sans perte reste le master.
output-alpha-title = L'enregistreur reçoit son propre rendu transparent ; l'aperçu et le stream restent normaux. Exportez en ProRes 4444 ou QTRLE depuis la liste des enregistrements — MP4/MKV aplatissent l'alpha.
output-split-events = Commencer aussi un nouveau fichier à… (chaque partie démarre exactement sur l'événement ; durée minimale 1 s)
output-split-on-scene = changement de scène
output-split-on-marker = marqueur
output-split-on-rundown = étape du conducteur
output-auto-markers = Poser automatiquement des marqueurs de chapitre sur les événements du studio (changement de scène, replay sauvegardé, reconnexion, images perdues, alarmes, règles)
output-auto-markers-title = Les marqueurs typés atterrissent dans les chapitres de l'enregistrement (mkv) ou le fichier .chapters.txt, à côté du raccourci manuel
output-pipeline-heading = Chaîne post-enregistrement
output-pipeline-explainer = À la fin d'un enregistrement, exécute ces étapes sur le fichier principal, dans l'ordre, en arrière-plan. Un jeu d'actions fermé — pas d'étape « exécuter une commande », par conception. La chaîne s'arrête au premier échec.
output-pipeline-enabled = Exécuter la chaîne après chaque enregistrement
output-pipeline-add = Ajouter une étape…
output-pipeline-up = Monter
output-pipeline-down = Descendre
output-pipeline-remove = Retirer l'étape
output-pipeline-template = Modèle de renommage (jetons CAP-M25)
output-pipeline-folder = Dossier
pipeline-queue = Chaîne post-enregistrement
pipeline-verify = Vérifier
pipeline-remux = Remuxer en MP4
pipeline-normalize = Normaliser le niveau sonore
pipeline-rename = Renommer
pipeline-move = Déplacer vers un dossier
pipeline-copy = Copier vers un dossier
pipeline-reveal = Afficher dans le gestionnaire de fichiers
pipeline-luaEvent = Notifier les scripts Lua
output-presets = Préréglages :

# --- SettingsStream.tsx ---
stream-title = Paramètres — Diffusion
stream-target-enabled = Cible { $index } activée
stream-target = Cible { $index }
stream-remove = Retirer
stream-service = Service
stream-canvas = Canevas
stream-canvas-main = Principal (programme)
stream-canvas-vertical = Vertical (9:16 — activez-le dans le studio)
stream-ingest-srt = URL d'ingestion SRT
stream-ingest-whip = URL du point de terminaison WHIP
stream-ingest-url = URL d'ingestion
stream-ingest-override = (remplacement — vide = le préréglage du service)
stream-key-srt = streamid (facultatif — ajouté en ?streamid=… ; traité comme un secret)
stream-key-whip = Jeton Bearer (facultatif — envoyé comme en-tête Authorization ; un secret)
stream-key-custom = Clé de flux (depuis votre serveur — traitée comme un secret)
stream-key-service = Clé de flux (depuis votre tableau de bord créateur — traitée comme un secret)
stream-key-aria = Clé de flux { $index }
stream-key-hide = Masquer
stream-key-show = Afficher
stream-encoder = Encodeur (H.264 — ce que RTMP, SRT et WHIP transportent tous)
stream-encoder-auto = Auto — le meilleur encodeur H.264 détecté
stream-encoder-unavailable = (indisponible ici)
stream-video-bitrate = Débit vidéo (kbps, CBR)
stream-audio-bitrate = Débit audio (kbps)
stream-fps = FPS
stream-keyframe = Intervalle d'image clé (s)
stream-audio-track = Piste audio (1–6)
stream-output-width = Largeur de sortie (0 = canevas)
stream-output-height = Hauteur de sortie (0 = canevas)
stream-add-target = + Ajouter une cible
stream-go-live-note = Passer en direct publie sur chaque cible activée en même temps, directement vers chaque plateforme. Les cibles ayant des réglages d'encodeur identiques partagent un seul encodage.
stream-auto-record = Démarrer l'enregistrement quand je passe en direct (l'enregistrement s'arrête tout de même indépendamment)
stream-session-report = Écrire un rapport de session (HTML + Markdown) à côté de l'enregistrement à la fin
stream-simulator-title = Simulateur réseau (répétitions)
stream-simulator-note = Ne façonne que les récepteurs locaux de la répétition — entraîne reconnexions et liaisons faibles. Un vrai Go Live n'est jamais dégradé.
stream-simulator-profile = Profil
stream-simulator-off = Désactivé
stream-simulator-hotel-wifi = Wi-Fi d'hôtel
stream-simulator-mobile-hotspot = Partage de connexion
stream-simulator-custom = Personnalisé
stream-simulator-bandwidth = Bande passante (kbps, 0 = illimitée)
stream-simulator-latency = Latence (ms)
stream-simulator-jitter = Gigue (± ms)
stream-simulator-outage-every = Coupure toutes les (s, 0 = jamais)
stream-simulator-outage-len = Durée de coupure (s)
stream-ffmpeg-note-before = Les codecs de diffusion passent par le composant ffmpeg à la demande étiqueté —
stream-ffmpeg-note-link = gérez-le ici
stream-ffmpeg-note-after = . L'enregistrement local continue quoi que fasse le flux.
stream-cancel = Annuler
stream-save = Enregistrer

# --- SettingsReplay.tsx ---
replay-title = Paramètres — Tampon de relecture
replay-length-15s = 15 s
replay-length-30s = 30 s
replay-length-1min = 1 min
replay-length-2min = 2 min
replay-length-5min = 5 min
replay-quality-low = Basse (3 Mbps)
replay-quality-standard = Standard (6 Mbps)
replay-quality-high = Haute (12 Mbps)
replay-length-presets = Préréglages de durée
replay-quality-presets = Préréglages de qualité
replay-length-seconds = Durée (secondes)
replay-video-bitrate = Débit vidéo (kbps)
replay-fps = FPS
replay-audio-track = Piste audio (1–6)
replay-note = Une fois armé, le tampon exécute son propre encodage léger dans un anneau borné sur disque — environ { $mb } Mo à ces réglages. L'enregistrement recolle l'anneau sans réencodage et ne touche jamais au flux ni à l'enregistrement. Les changements s'appliquent au prochain armement.
replay-cancel = Annuler
replay-save = Enregistrer

# --- SettingsRemote.tsx ---
remote-title = Paramètres — Contrôle à distance
remote-enable = Activer l'API distante WebSocket
remote-password = Mot de passe (requis — les contrôleurs s'authentifient avec)
remote-password-placeholder = un mot de passe pour vos contrôleurs
remote-password-hide = Masquer
remote-password-show = Afficher
remote-port = Port
remote-allow-lan = Autoriser les connexions LAN (par défaut, cette machine uniquement)
remote-note = Désactivé = le port est fermé. Activé = un WebSocket protégé par mot de passe sur 127.0.0.1 (ou votre LAN si vous y consentez) qui peut changer de scène, exécuter la transition, démarrer/arrêter le flux et l'enregistrement, enregistrer des relectures et régler les coupures/volumes — les mêmes actions que l'interface, rien de plus. Il ne peut pas lire de fichiers. Traitez le mot de passe comme tout identifiant ; préférez cette machine uniquement, sauf si vous contrôlez spécifiquement depuis un autre appareil.
remote-password-required = Un mot de passe est requis pour activer l'API distante.
remote-cancel = Annuler
remote-save = Enregistrer

# --- SettingsHotkeys.tsx ---
hotkeys-title = Paramètres — Raccourcis
hotkeys-record = Démarrer / arrêter l'enregistrement
hotkeys-go-live = Passer en direct / Terminer le flux
hotkeys-transition = Transition du mode Studio
hotkeys-save-replay = Enregistrer la relecture (N dernières secondes)
hotkeys-add-marker = Déposer un marqueur de chapitre (enregistrement)
hotkeys-note = Les raccourcis sont globaux — ils se déclenchent pendant que d'autres applications ont le focus. Vide = non attribué. Les touches push-to-talk/mute du mixeur se trouvent dans le menu ⋯ de chaque tranche. Sous Linux/Wayland, les raccourcis globaux peuvent être indisponibles (une limite du compositeur) — les boutons continuent de fonctionner.
hotkeys-cancel = Annuler
hotkeys-save = Enregistrer

# --- WorkspaceDialog.tsx ---
workspace-title = Profils et collections de scènes
workspace-profiles = Profils
workspace-profiles-hint = Un profil est vos paramètres — cible de diffusion, sortie, raccourcis. Changez selon l'émission ou la plateforme.
workspace-collections = Collections de scènes
workspace-collections-hint = Une collection est vos scènes + sources. Créer duplique l'actuelle comme point de départ.
workspace-active = Active
workspace-switch-to = Basculer vers { $name }
workspace-active-marker = ● active
workspace-new-name-placeholder = nouveau nom…
workspace-new-name-label = Nouveau nom de { $title }
workspace-create = Créer

# --- OBS import (CAP-M02) ---
workspace-import-obs = Importer depuis OBS…
workspace-import-obs-hint = Importez une collection de scènes OBS (son scenes.json). Votre collection actuelle est d'abord enregistrée.
workspace-import-busy = Importation…
workspace-pack-title = Pack de collection de scènes
workspace-pack-export = Exporter le pack…
workspace-pack-exporting = Exportation…
workspace-pack-import = Importer un pack…
workspace-pack-importing = Importation…
workspace-pack-hint = Un .fcappack regroupe la collection active et ses ressources locales dans un seul fichier portable — partagez une mise en page entière, sans serveur. L'import le pose comme une nouvelle collection et bascule dessus.
workspace-pack-exported = « { $name } » exportée — { $bundled } ressource(s) incluse(s), { $external } externe(s).
workspace-pack-imported = « { $name } » importée — { $scenes } scène(s), { $relinked } ressource(s) reliée(s) à nouveau, { $external } externe(s).
workspace-pack-held = { $held } source(s) réseau arrivée(s) en attente : chacune ne démarre que lorsque vous appuyez sur son ↻ Réessayer.
workspace-compare = Comparer et fusionner…
compare-title = Comparer et fusionner
compare-intro = Comparez la collection active à une autre et n'importez que les changements que vous choisissez. Rien ne quitte cette machine.
compare-target-label = Comparer avec
compare-target-none = Choisir une collection…
compare-target-pack = Depuis un fichier de pack…
compare-against = vs { $name }
compare-comparing = Comparaison…
compare-no-diff = Aucune différence — les collections sont identiques.
compare-select-all = Tout sélectionner
compare-clear = Effacer
compare-merge-hint = Choisir une scène importe aussi les sources qu'elle utilise.
compare-sources-title = Sources
compare-scenes-title = Scènes
compare-kind-added = Ajouté
compare-kind-removed = Supprimé
compare-kind-modified = Modifié
compare-renamed = était « { $from } »
compare-reordered = réempilé
compare-apply = Appliquer { $count }
compare-apply-none = Sélectionnez des changements à appliquer
compare-applying = Application…
compare-aspect-source = source
compare-aspect-transform = position
compare-aspect-visibility = visibilité
compare-aspect-outputs = sorties
compare-aspect-filters = filtres
compare-aspect-lock = verrou
compare-aspect-blend = fusion
compare-aspect-scaling = mise à l'échelle
compare-aspect-backdrop = arrière-plan
compare-aspect-reveal = révélation
compare-aspect-name = nom
compare-aspect-settings = réglages
compare-aspect-audio = audio
workspace-snapshots = Instantanés…
snapshots-title = Instantanés
snapshots-intro = Des points de contrôle nommés de cette collection auxquels revenir — conservés à dessein, au-delà de l'enregistrement automatique et de l'annulation. Stockés en local.
snapshots-name-placeholder = Nommer ce point de contrôle…
snapshots-create = Enregistrer l'instantané
snapshots-empty = Aucun instantané pour l'instant — enregistrez-en un pour garder un point de contrôle nommé auquel revenir.
snapshots-usage = { $count } sur { $cap } conservés · { $size }
snapshots-scenes = { $scenes } scènes · { $sources } sources
snapshots-restore = Restaurer
snapshots-compare = Comparer
snapshots-delete = Supprimer l'instantané
snapshots-delete-aria = Supprimer l'instantané « { $name } »
snapshots-restore-confirm = Restaurer cet instantané ? Votre mise en page actuelle est d'abord enregistrée comme instantané.

# --- Phase 8 (backup / theme editor / dock presets / settings search / quick actions) ---
workspace-backup = Sauvegarde et restauration…
backup-title = Sauvegarde et restauration
backup-intro = Enregistrez tout votre studio — paramètres, profils, collections de scènes — dans un seul fichier, et restaurez-le ici ou sur une nouvelle machine.
backup-export = Exporter la sauvegarde…
backup-exporting = Exportation…
backup-exported = { $collections } collection(s) et { $profiles } profil(s) sauvegardés ({ $size }).
backup-restore = Restaurer depuis une sauvegarde…
backup-secrets-note = Les clés de diffusion et les mots de passe ne sont jamais inclus dans une sauvegarde — ressaisissez-les après la restauration.
backup-restore-from = Sauvegarde effectuée le { $created } (v{ $version })
backup-restore-settings = Paramètres
backup-restore-collections = Collections de scènes ({ $count })
backup-restore-profiles = Profils ({ $count })
backup-restore-apply = Restaurer la sélection
backup-restoring = Restauration…
backup-restored = Restauré.
backup-restart-note = Redémarrez Freally Capture pour charger les collections et profils restaurés.
backup-cancel = Annuler
theme-editor-title = Palette personnalisée
theme-color-bg = Arrière-plan
theme-color-panel = Panneau
theme-color-text = Texte
theme-color-muted = Atténué
theme-color-accent = Accent
theme-color-accent2 = Accent 2
theme-contrast-text-bg = Texte sur l'arrière-plan
theme-contrast-text-panel = Texte sur le panneau
theme-contrast-muted-bg = Atténué sur l'arrière-plan
theme-contrast-accent-bg = Accent sur l'arrière-plan
theme-contrast-low = (visez ≥ { $min }:1)
theme-reset = Réinitialiser au thème sombre
theme-export = Exporter .fctheme…
theme-import = Importer .fctheme…
workspace-dock-presets = Dispositions des docks
workspace-dock-preset-placeholder = Enregistrer la disposition actuelle sous…
workspace-dock-preset-save = Enregistrer
workspace-dock-preset-apply = Basculer vers « { $name } »
workspace-dock-preset-delete = Supprimer la disposition « { $name } »
workspace-dock-presets-hint = Une disposition mémorise le dock des statistiques et l'orientation du mélangeur. Cliquez sur l'une d'elles pour y basculer.
settings-search-placeholder = Rechercher dans les paramètres…
settings-search-none = Aucun paramètre correspondant.
settings-changed = Modifié depuis l'ouverture
menu-tools-quick-actions = Actions rapides…
menu-tools-featured-chat = Message de chat en vedette…
quick-actions-title = Actions rapides
quick-actions-empty = Aucun bouton pour l'instant — cliquez sur Modifier pour en ajouter.
quick-actions-edit = Modifier
quick-actions-done = Terminé
quick-actions-add-page = Page
quick-actions-label = Libellé du bouton
quick-actions-color = Couleur du bouton
quick-actions-add = Ajouter un bouton
quick-actions-remove = Supprimer « { $name } »
quick-actions-delete-page = Supprimer « { $name } »
quick-actions-hint = Les boutons déclenchent les mêmes commandes du studio que les raccourcis et le panneau LAN — scènes, macros et pads du soundboard compris. Les boutons de commande apparaissent aussi sur le panneau LAN.
quick-actions-cmd-transition = Transition
quick-actions-cmd-startStream = Passer en direct
quick-actions-cmd-stopStream = Terminer le direct
quick-actions-cmd-startRecording = Démarrer l'enregistrement
quick-actions-cmd-stopRecording = Arrêter l'enregistrement
quick-actions-cmd-pauseRecording = Mettre l'enregistrement en pause
quick-actions-cmd-addMarker = Ajouter un marqueur
quick-actions-cmd-armReplay = Armer le replay
quick-actions-cmd-saveReplay = Enregistrer le replay
quick-actions-cmd-setStudioMode = Basculer le mode studio
quick-actions-cmd-scene = Basculer vers la scène…
quick-actions-cmd-macro = Exécuter la macro…
quick-actions-cmd-soundboard = Pad du soundboard…
quick-actions-value-scene = Nom de la scène
quick-actions-value-macro = Nom de la macro
quick-actions-value-soundboard = ID du pad
teleprompter-stop = Arrêter
about-portable-on = Mode portable : activé — toutes les données de l'app sont stockées à côté de l'app.
about-portable-off = Mode portable : désactivé. Ajoutez un fichier « { $marker } » à côté de l'app pour la lancer en totale autonomie (mode clé USB).
about-portable-data = Dossier de données : { $path }
workspace-import-title = « { $name } » importée
workspace-import-summary = { $scenes } scènes · { $sources } sources · { $items } éléments
workspace-import-dismiss = Fermer
workspace-import-clean = Tout a été importé correctement.
workspace-import-geometry-caveat = Les tailles et positions sont ajustées d'après la disposition OBS — vérifiez chaque scène et resélectionnez les périphériques de capture.
workspace-import-notes-title = Importé avec remarques
workspace-import-skipped-title = Non importé
import-note-needsReselect = Resélectionner l'appareil/l'écran/la fenêtre
import-note-gameCaptureAsWindow = Capture de jeu → Capture de fenêtre
import-note-referencesFile = Vérifier le chemin du fichier
import-note-filterDropped = Certains filtres non pris en charge
import-note-geometryApproximated = Position/taille approximées
import-skip-unsupportedKind = Aucun type de source équivalent
import-skip-group = Les groupes ne sont pas encore pris en charge

# --- Missing-file doctor (CAP-M03) ---
palette-doctor = Relier les fichiers manquants…
doctor-title = Fichiers manquants
doctor-scanning = Analyse…
doctor-all-good = Tous les fichiers référencés sont présents. Rien à relier.
doctor-intro = { $count } fichiers référencés sont introuvables sur cet ordinateur. Indiquez le nouvel emplacement de chacun — chaque scène qui l'utilise est corrigée d'un coup.
doctor-relinked = { $count } références reliées.
doctor-uses = utilisé { $count }×
doctor-locate = Localiser…
doctor-locate-folder = Chercher dans un dossier…
doctor-locate-folder-hint = Choisissez un dossier ; chaque fichier manquant est retrouvé par son nom et relié.
doctor-kind-image = image
doctor-kind-media = média
doctor-kind-slideshow = diaporama
doctor-kind-font = police
doctor-kind-lut = LUT
doctor-kind-mask = masque
history-relinkFiles = Relier les fichiers

# --- ScriptsDialog.tsx ---
scripts-title = Scripts (Lua)
scripts-empty = Aucun script pour l'instant — ajoutez un fichier .lua. Voir scripts/sample.lua pour l'API : réagissez aux événements de passage en direct/scène/enregistrement et pilotez les mêmes commandes que l'API distante.
scripts-enable = Activer { $path }
scripts-remove = Retirer { $path }
scripts-path-label = Chemin du script
scripts-add = Ajouter
scripts-note = Les scripts s'exécutent en bac à sable — aucun accès aux fichiers ni à l'OS ; ils ne peuvent appeler que les mêmes commandes du studio que l'API distante (changer de scène, transition, enregistrer/diffuser/relecture, coupures). Une erreur de script est journalisée et contenue. Les changements s'appliquent en moins d'une seconde.
scripts-error-not-lua = Pointez vers un fichier .lua.

# --- BrowserDock.tsx ---
browser-dock-title = Docks navigateur
browser-dock-empty = Aucun dock pour l'instant — ajoutez un chat détaché, une page d'alertes ou vos boutons web Companion.
browser-dock-open = Ouvrir
browser-dock-remove = Retirer { $name }
browser-dock-name-placeholder = nom (ex. Chat Twitch)
browser-dock-name-label = Nom du dock
browser-dock-url-label = URL du dock
browser-dock-note = Un dock s'ouvre comme sa propre fenêtre que vous pouvez placer à côté du studio. La page n'a aucun accès à l'application — elle ne fait que s'afficher. URLs http(s) uniquement ; les docks ne s'ouvrent que lorsque vous cliquez sur Ouvrir.
browser-dock-error-name = Nommez le dock (ex. Chat Twitch).
browser-dock-error-url = Une URL de dock doit commencer par http:// ou https://.

# --- studio-preview-pane ---
studio-preview-label = Aperçu du Mode Studio
studio-preview-heading = Aperçu
studio-preview-hint = cliquez sur une scène pour la charger ici
studio-preview-empty = L’aperçu apparaîtra ici.
studio-preview-mirrors = reflète le direct
studio-preview-transition-select = Transition
studio-preview-duration = Durée de la transition (ms)
studio-preview-commit-title = Valider l’aperçu → le direct via la transition (le public le voit)
studio-preview-transitioning = Transition en cours…
studio-preview-transition-button = Transition ⇄
studio-preview-luma-placeholder = image de balayage en niveaux de gris (png/jpg)
studio-preview-luma-label = Image de balayage Luma
studio-preview-browse = Parcourir…
studio-preview-filter-images = Images
studio-preview-filter-video = Vidéo
studio-preview-stinger-placeholder = vidéo Stinger (le ProRes 4444 .mov conserve son canal alpha)
studio-preview-stinger-label = Fichier vidéo Stinger
studio-preview-stinger-cut-label = Point de coupe du Stinger (ms)
studio-preview-stinger-cut-title = Moment où le changement de scène se produit sous le Stinger (ms dans la transition)
studio-preview-stinger-matte-label = Cache de piste
studio-preview-stinger-matte-title = Comment un Stinger à cache de piste intègre la transparence : le remplissage et son cache côte à côte (horizontal) ou empilés (vertical)
studio-preview-stinger-duck-label = Atténuer le programme
studio-preview-stinger-duck-title = Atténuer l'audio du programme sous l'audio propre du Stinger pendant sa lecture (0 = désactivé)
studio-preview-stinger-duck-unit = dB

# --- transition kinds (rendered from TRANSITION_KINDS in api/types.ts) ---
transition-kind-cut = Coupe
transition-kind-fade = Fondu
transition-kind-slide-left = Glissement ←
transition-kind-slide-right = Glissement →
transition-kind-slide-up = Glissement ↑
transition-kind-slide-down = Glissement ↓
transition-kind-swipe-left = Balayage ←
transition-kind-swipe-right = Balayage →
transition-kind-luma-linear = Balayage Luma (linéaire)
transition-kind-luma-radial = Balayage Luma (radial)
transition-kind-luma-horizontal = Balayage Luma (horizontal)
transition-kind-luma-diamond = Balayage Luma (losange)
transition-kind-luma-clock = Balayage Luma (horloge)
transition-kind-image = Balayage image (personnalisé)
transition-kind-stinger = Stinger (vidéo)
transition-kind-move = Déplacement (morphing)

# --- stinger track-matte modes (rendered from STINGER_MATTES in api/types.ts) ---
stinger-matte-none = Aucun
stinger-matte-horizontal = Côte à côte
stinger-matte-vertical = Empilé

# --- stream services (rendered from STREAM_SERVICES in api/types.ts) ---
stream-service-twitch = Twitch
stream-service-youtube = YouTube
stream-service-kick = Kick
stream-service-facebook = Facebook
stream-service-trovo = Trovo
stream-service-custom = Personnalisé (RTMP/RTMPS)
stream-service-srt = SRT (auto-hébergé)
stream-service-whip = WHIP (WebRTC)

# --- about (TASK-907) ---
about-title = À propos
about-tagline = Enregistrez et diffusez comme un studio — sans compte ni cloud.
about-version = Version
about-created-by = Créé par
about-project-started = Projet démarré
about-first-stable = Première version stable
about-first-stable-pending = Pas encore — la 1.0.0 est en cours
about-platform = Plateforme
about-local-first = Freally Capture fonctionne entièrement sur votre machine. Aucun compte, aucune télémétrie, aucun cloud — la seule chose qui quitte votre ordinateur est le flux que vous avez choisi d'envoyer.
about-website = Site web
about-issues = Signaler un problème
about-license = Licence
about-eula = EULA
about-third-party = Mentions des tiers
about-check-updates = Vérifier les mises à jour…

# --- unified settings modal (TASK-906) ---
settings-title = Paramètres
settings-language-section = Langue
settings-language = Langue de l'interface
settings-language-system = Valeur par défaut du système
settings-language-note = Une langue choisie ici est mémorisée. « Valeur par défaut du système » suit votre système d'exploitation. Le texte non traduit revient à l'anglais.
settings-appearance-section = Apparence
settings-theme = Thème
settings-theme-dark = Sombre
settings-theme-light = Clair
settings-theme-custom = Personnalisé
settings-accent = Accent
settings-general-section = Général
settings-show-stats-dock = Afficher le panneau de statistiques
settings-open-about = À propos…

# --- command palette (TASK-904) ---
palette-title = Palette de commandes
palette-search = Rechercher des scènes, sources et actions
palette-placeholder = Rechercher des scènes, sources, actions…
palette-no-results = Aucun résultat pour “{ $query }”
palette-hint = ↑ ↓ pour se déplacer · Enter pour exécuter · Esc pour fermer
palette-group-scenes = Scène
palette-group-sources = Source
palette-group-actions = Action
palette-transition = Transition Aperçu → Direct
palette-save-replay = Enregistrer la rediffusion
palette-add-marker = Ajouter un marqueur de chapitre
palette-vertical-canvas = Canevas vertical (9:16)…

# --- first-run wizard (TASK-903 + TASK-905) ---
wizard-title = Bienvenue dans Freally Capture
wizard-welcome = Deux étapes rapides : voir ce dont votre machine est capable, puis créer une scène. Cela prend une trentaine de secondes, et vous pourrez tout changer plus tard.
wizard-local-first = Rien de tout cela ne quitte votre ordinateur. Freally Capture n'a ni comptes, ni télémétrie, ni cloud.
wizard-start = C'est parti
wizard-skip = Ignorer
wizard-hardware-title = Ce dont votre machine est capable
wizard-probing = Analyse de votre carte graphique et de votre processeur…
wizard-encoder = Encodeur
wizard-canvas = Canevas
wizard-bitrate = Débit
wizard-probe-found = Trouvé : { $gpus } · { $cores } cœurs physiques
wizard-no-gpu = aucun GPU dédié
wizard-apply = Utiliser ces paramètres
wizard-keep-current = Garder ce que j'ai
wizard-template-title = Commencer avec une scène
wizard-template-screen = Capturer mon écran
wizard-template-screen-note = Ajoute une Capture d'écran de votre moniteur principal. Le point de départ le plus courant.
wizard-template-empty = Partir de zéro
wizard-template-empty-note = Une scène vide. Ajoutez vous-même des sources avec le bouton +.
wizard-done = Tout est prêt.
wizard-done-hint = Appuyez sur Ctrl+K à tout moment pour rechercher des scènes, des sources et des actions. Les paramètres se trouvent derrière le bouton ⚙.
wizard-close = Commencer à diffuser

# --- auto-config reasons (rendered by the wizard; keys come from Rust) ---
autoconfig-reason-hardware = Votre carte graphique peut encoder la vidéo toute seule, ce qui laisse le processeur libre pour le reste du studio.
autoconfig-reason-software = Aucun encodeur matériel utilisable n'a été trouvé, c'est donc le processeur qui encodera. Ça fonctionne, mais ça sollicite davantage le CPU.
autoconfig-reason-quality-hardware = 1080p à 60 images par seconde, à un débit accepté par toutes les grandes plateformes.
autoconfig-reason-quality-software = 30 images par seconde, car l'encodage logiciel à 60 fait perdre des images sur la plupart des processeurs.
autoconfig-reason-quality-low-cores = Un débit plus faible, car ce processeur a peu de cœurs et l'encodage logiciel les disputera au compositeur.

# --- screen-reader announcements (TASK-901, aria-live) ---
announce-recording-started = Enregistrement démarré
announce-recording-paused = Enregistrement en pause
announce-recording-stopped = Enregistrement arrêté
announce-live-started = Vous êtes en direct
announce-live-ended = Diffusion terminée
announce-reconnecting = Connexion perdue, reconnexion en cours
announce-stream-failed = Échec de la diffusion
announce-frames-dropped = Images perdues : { $count }

# CAP-M01 — undo/redo edit history
palette-undo = Annuler
palette-redo = Rétablir
palette-edit-history = Historique des modifications…
history-title = Historique des modifications
history-empty = Rien à annuler pour l’instant.
history-current = État actuel
history-close = Fermer
history-addScene = Ajouter une scène
history-renameScene = Renommer la scène
history-removeScene = Supprimer la scène
history-reorderScene = Réorganiser les scènes
history-addSource = Ajouter une source
history-removeSource = Supprimer la source
history-reorderSource = Réorganiser les sources
history-renameSource = Renommer la source
history-transformSource = Déplacer la source
history-toggleVisibility = Basculer la visibilité
history-toggleOutputVisibility = Basculer la visibilité par sortie
history-toggleLock = Basculer le verrouillage
history-setBlendMode = Changer le mode de fusion
history-editSourceProperties = Modifier les propriétés
history-applyLayout = Organiser la disposition
history-moveToSeat = Placer à l’emplacement
history-groupSources = Grouper les sources
history-ungroupSources = Dégrouper les sources
history-toggleGroupVisibility = Basculer le groupe
history-setSceneAudio = Audio de la scène
history-setVerticalCanvas = Canevas vertical
history-addFilter = Ajouter un filtre
history-removeFilter = Supprimer le filtre
history-reorderFilter = Réorganiser les filtres
history-editFilter = Modifier le filtre
history-toggleFilter = Basculer le filtre
history-setVolume = Ajuster le volume
history-toggleMute = Basculer la sourdine
history-setMonitor = Changer le monitoring
history-setTracks = Changer les pistes
history-setSyncOffset = Ajuster la synchro A/V
history-setAudioHotkeys = Raccourcis audio

# CAP-M04 — alignment aids
settings-alignment-section = Aides d’alignement
settings-smart-guides = Repères intelligents (aimantation au déplacement)
settings-safe-areas = Zones de sécurité
settings-rulers = Règles
align-group = Aligner sur le canevas
align-left = Aligner à gauche
align-hcenter = Centrer horizontalement
align-right = Aligner à droite
align-top = Aligner en haut
align-vcenter = Centrer verticalement
align-bottom = Aligner en bas

# --- Arrange + custom guides (CAP-M04 follow-on) ---
arrange-group = Aligner et répartir la sélection
arrange-left = Aligner les bords gauches
arrange-hcenter = Centrer horizontalement
arrange-right = Aligner les bords droits
arrange-top = Aligner les bords supérieurs
arrange-vcenter = Centrer verticalement
arrange-bottom = Aligner les bords inférieurs
distribute-h = Répartir horizontalement
distribute-v = Répartir verticalement
guides-group = Repères
guides-add-v = Ajouter un repère vertical
guides-add-h = Ajouter un repère horizontal
guides-clear = Effacer tous les repères
history-arrangeItems = Organiser les éléments
history-editGuides = Modifier les repères

# CAP-M05 — edit transform + copy/paste
transform-title = Modifier la transformation — { $name }
transform-anchor = Ancre
transform-x = X
transform-y = Y
transform-w = W
transform-h = H
transform-rotation = Rotation
transform-crop = Rognage
transform-crop-left = Gauche
transform-crop-top = Haut
transform-crop-right = Droite
transform-crop-bottom = Bas
transform-no-size = La taille et le rognage seront disponibles dès que la source communiquera ses dimensions.
transform-copy = Copier la transformation
transform-paste = Coller la transformation
transform-close = Fermer
filters-copy = Copier les filtres ({ $count })
filters-paste = Coller les filtres ({ $count })
palette-edit-transform = Modifier la transformation…
history-pasteFilters = Coller les filtres

# CAP-M26 — keying workbench
workbench-title = Atelier d'incrustation — { $name }
workbench-mode-keyed = Incrusté
workbench-mode-source = Source
workbench-mode-matte = Cache
workbench-mode-split = Partagé
workbench-eyedropper = Pipette
workbench-eyedropper-hint = Cliquez sur la source pour prélever la couleur d'incrustation.
workbench-loupe = Loupe
workbench-split = Partage
workbench-preview-alt = Aperçu de l'atelier d'incrustation
workbench-tune = Régler
workbench-close = Fermer

# CAP-M06 — multiview monitor
multiview-title = Multiview
multiview-program = PGM
multiview-preview = PVW
multiview-hint-cut = Cliquez sur une scène pour y couper.
multiview-hint-stage = Cliquez sur une scène pour la préparer en aperçu.
palette-multiview = Moniteur multiview

# CAP-M07 — projectors
projector-title = Ouvrir un projecteur
projector-source = Source
projector-target-program = Programme
projector-target-preview = Aperçu
projector-target-scene = Scène…
projector-target-source = Source…
projector-target-multiview = Multiview
projector-which-scene = Quelle scène
projector-which-source = Quelle source
projector-none = Rien à afficher
projector-display = Écran
projector-windowed = Fenêtre flottante (cet écran)
projector-display-option = Écran { $n } — { $w }×{ $h }
projector-primary = (principal)
projector-open = Ouvrir
projector-cancel = Annuler
projector-exit-hint = Appuyez sur Échap pour quitter
palette-projector = Ouvrir un projecteur…

# CAP-M08 — still-frame grab
palette-still = Capturer une image…
still-saved-toast = Image enregistrée : { $name }
still-failed-toast = Échec de la capture d'image : { $error }
hotkeys-still = Capturer une image

# CAP-M13 — source health dashboard
palette-source-health = Santé des sources…
palette-av-sync = Calibrage de synchro A/V…
palette-hotkey-audit = Carte des raccourcis…
palette-featured-chat = Message de chat en vedette…
featured-chat-title = Message de chat en vedette
featured-chat-intro = Épinglez une ligne de chat récente comme bannière en bas du programme — les spectateurs du direct et de l'enregistrement la voient. L'épingle disparaît au redémarrage ; les couleurs sont conservées.
featured-chat-empty = Pas encore de chat — ajoutez une source Superposition de chat et pointez-la vers votre chaîne ; les lignes apparaîtront ici à leur arrivée.
featured-chat-pinned = À l'antenne :
featured-chat-pin = Mettre en vedette
featured-chat-clear = Retirer
featured-chat-bg = Couleur de la bannière
featured-chat-text = Couleur du texte
featured-chat-note = La bannière se place en bas au centre, au-dessus de chaque scène — retirez-la pour la sortir de l'antenne.
health-title = Santé des sources
health-col-source = Source
health-col-state = État
health-col-resolution = Résolution
health-col-fps = FPS
health-col-last-frame = Dernière image
health-col-dropped = Ignorées
health-col-retries = Redémarrages
health-col-actions = Actions
health-state-live = En direct
health-state-waiting = En attente
health-state-error = Erreur
health-state-inactive = Inactive
health-restart = Redémarrer
health-properties = Propriétés
health-empty = Cette collection n'a pas encore de sources.
health-seconds = { $value } s

# CAP-M23 — quit guard + orderly shutdown
quit-title = Quitter Freally Capture ?
quit-body = Quitter maintenant effectuera en toute sécurité, dans l'ordre :
quit-consequence-stream = Terminer le direct et se déconnecter du service.
quit-consequence-recording = Arrêter l'enregistrement et finaliser ses fichiers.
quit-consequence-replay = Arrêter le tampon de relecture — les images non enregistrées sont perdues.
quit-confirm = Quitter en sécurité
quit-quitting = Fermeture…
quit-cancel = Annuler

# CAP-M11 — crash-safe recording salvage
salvage-title = Récupérer les enregistrements interrompus ?
salvage-body = La dernière session s'est terminée de façon inattendue pendant l'écriture de ces enregistrements. La réparation crée une copie lisible à côté de l'original — le fichier d'origine n'est jamais modifié.
salvage-repair = Réparer
salvage-repairing = Réparation…
salvage-done = Réparé
salvage-repaired = Réparé → { $name }
salvage-failed = Échec de la réparation : { $error }
salvage-dismiss = Pas maintenant

# CAP-M12 — mid-session encoder failover
fallback-toast-stream = Panne de l'encodeur — passage de { $from } à { $to }. Le direct s'est reconnecté et continue.
fallback-toast-recording = Panne de l'encodeur — passage de { $from } à { $to }. L'enregistrement continue dans un nouveau fichier.
fallback-note = Encodeur de repli : { $from } → { $to }

# CAP-M10 — broadcast safety alarms
alarm-silentAudio = Le son du programme est devenu muet
alarm-clipping = Le son du programme sature
alarm-black = L'image du programme est noire
alarm-frozen = L'image du programme n'a pas changé depuis un moment
alarm-lowDisk = Espace disque : environ { $minutes } min restantes au débit actuel
alarm-dismiss = Ignorer l'alarme
alarm-cleared = Résolu : { $alarm }

# CAP-M22 — panic button
palette-panic = Panique — couper vers l'écran de confidentialité
panic-banner-title = Panique
panic-banner-body = Le programme affiche l'écran de confidentialité ; tout l'audio est coupé et les captures arrêtées. Le direct et l'enregistrement continuent.
panic-restore = Restaurer…
panic-restore-confirm = Restaurer le programme ?
panic-restore-yes = Restaurer
panic-restore-cancel = Annuler
hotkeys-panic = Panique (écran de confidentialité)
hotkeys-timer-toggle = Démarrer/mettre en pause tous les minuteurs
hotkeys-timer-reset = Réinitialiser tous les minuteurs
panic-slate-color = Couleur de l'écran de panique
panic-slate-image = Image de l'écran de panique
panic-slate-image-placeholder = Chemin d'image facultatif

# CAP-M24 — redacted diagnostics bundle
diag-title = Paquet de diagnostic
diag-intro = Exporte un .zip expurgé (instantané de configuration, sonde d'encodeurs, statistiques récentes — jamais de secrets, chemins ni noms) à joindre à la main à un ticket GitHub. Rien n'est envoyé.
diag-preview = Voir le contenu
diag-hide-preview = Masquer l'aperçu
diag-export = Exporter le .zip
diag-exported = Exporté : { $path }

# CAP-M09 — go-live pre-flight checklist
preflight-title = Vérification avant direct
preflight-intro = Chaque point bloquant doit être vert ; le reste est un rappel honnête.
preflight-item-targets = Cibles configurées (clé/URL)
preflight-item-encoder = Un encodeur utilisable est disponible
preflight-item-sources = Toutes les sources saines
preflight-item-disk = Espace disque pour l'enregistrement
preflight-item-mic = Niveau du micro
preflight-item-desktopAudio = Niveau de l'audio du bureau
preflight-item-replay = Tampon de relecture armé
preflight-targets-detail = { $count } activée(s)
preflight-sources-detail = { $count } source(s) en erreur
preflight-disk-detail = ~{ $minutes } min au débit actuel
preflight-fix-stream = Paramètres du stream…
preflight-fix-components = Composants…
preflight-fix-sources = Santé des sources…
preflight-fix-replay = Armer
preflight-optional = facultatif
preflight-hold = Bloquer le direct tant que tout n'est pas vert
preflight-cancel = Annuler
preflight-go-anyway = Passer en direct quand même
preflight-go-live = Passer en direct


# =============================================================
# --- Scene backdrop (wallpaper) + Flip filter ---
# =============================================================
scenes-backdrop = Arrière-plan
scenes-backdrop-aria = Arrière-plan de { $name }
backdrop-title = Arrière-plan — { $name }
backdrop-hint = Un fond épinglé derrière tout dans cette scène : une image, un GIF animé ou une vidéo en boucle. Votre capture reste toujours au-dessus ; faites défiler sur le canevas pour zoomer.
backdrop-choose = Choisir une image ou une vidéo…
backdrop-remove = Retirer l’arrière-plan
backdrop-none = Aucun arrière-plan.
backdrop-position = Position
backdrop-split-full = Canevas entier
backdrop-split-fit = Ajuster
backdrop-split-left = Moitié gauche
backdrop-split-right = Moitié droite
backdrop-split-top = Moitié haute
backdrop-split-bottom = Moitié basse
backdrop-sync = Démarrer la lecture avec l’enregistrement
backdrop-sync-hint = Reste sur la première image jusqu’à l’enregistrement ; chaque prise relance la vidéo du début.
backdrop-preview-play = Lire l’aperçu
backdrop-preview-pause = Mettre l’aperçu en pause
backdrop-filter-all = Arrière-plans (images et vidéo)
backdrop-filter-images = Images
backdrop-filter-media = Vidéo et GIF
sources-backdrop-badge = Fond d’écran (épinglé tout en bas)
sources-backdrop-pinned = L’arrière-plan reste épinglé tout en bas
filters-name-flip = Miroir
filters-flip-horizontal = Horizontal
filters-flip-vertical = Vertical
history-setSceneBackdrop = Définir l’arrière-plan
history-setBackdropSplit = Déplacer l’arrière-plan
history-setBackdropSync = Synchro enregistrement de l’arrière-plan
backdrop-scrub = Position de lecture
backdrop-loop = Boucle
backdrop-reverse = Lire à l’envers
backdrop-reverse-hint = L’inversion génère une copie inversée une seule fois (les vidéos nécessitent le composant ffmpeg ; les GIF s’inversent instantanément) — le premier basculement peut prendre du temps sur les gros fichiers.
filters-scaling = Mise à l’échelle
filters-scaling-hint = Modes pixel-perfect pour le contenu rétro/pixel ; Entier cale aussi la taille dessinée sur des multiples exacts (les poignées montrent la taille logique).
filters-scaling-auto = Lisse
filters-scaling-nearest = Plus proche voisin
filters-scaling-integer = Entier (× exacts)
filters-scaling-sharp = Bilinéaire net
history-setScaling = Changer la mise à l’échelle
hotkeys-zoom-100 = Zoom : réinitialiser (100 %)
hotkeys-zoom-150 = Zoom : rapprocher à 150 %
hotkeys-zoom-200 = Zoom : rapprocher 2×
sources-follow-title = Suivre le curseur pendant le zoom (Windows ; faites défiler sur le canevas pour zoomer)
sources-follow-item = Basculer le suivi du curseur pour { $name }
filters-autocrop = ✂ Rogner les bandes noires
filters-autocrop-title = Analyse l’image suivante à la recherche de bandes noires et les rogne (annulable). Les scènes sombres ne sont jamais rognées.
filters-autocrop-follow = Revérifier au changement de résolution
history-autoCrop = Rognage auto des bandes noires
sources-link-audio = Capturer aussi l’audio de cette appli (lié : masquer coupe le son, retirer la fenêtre le retire)
history-addLinkedWindow = Ajouter fenêtre + audio lié
sources-hdr-title = Cet écran est HDR — ouvrir le tone-mapping (le canevas reste SDR)
sources-hdr-item = Tone-mapping HDR de { $name }
sources-hdr-dialog-title = HDR → SDR — { $name }
sources-hdr-hint = Cet écran émet du HDR. Sans tone-mapping, les hautes lumières saturent et la capture paraît délavée sur le canevas SDR. Les changements s’appliquent à l’image suivante.
sources-hdr-enable-suggested = Activer la suggestion (maxRGB, 200 nits)
sources-hdr-operator = Opérateur
sources-hdr-op-clip = Écrêtage (désactivé)
sources-hdr-op-maxrgb = maxRGB (teinte préservée)
sources-hdr-op-reinhard = Reinhard
sources-hdr-op-bt2408 = Coude BT.2408 (SDR exact)
sources-hdr-paper-white = Blanc papier
sources-hdr-nits = nits
projector-target-passthrough = Moniteur direct (faible latence)
projector-which-device = Périphérique
projector-passthrough-none = Ajoutez d’abord un écran, une fenêtre ou un périphérique de capture.
projector-passthrough-about = Images brutes du périphérique — sans scènes, sans filtres, sans compositeur. Affiche une latence mesurée ; l’audio reste monitoré via la tranche du mixeur.
projector-passthrough-hint = Direct — Échap ferme
projector-latency = { $ms } ms
projector-latency-measuring = mesure…
automation-title = Automatisation — règles, macros et variables
automation-about = Rules run studio actions when something happens. Actions come from one fixed list — the same commands the remote API exposes — so a rule can never name a file, run a program, or reach the network. Every rule ships off; nothing runs until you enable it.
automation-rules = Règles
automation-add-rule = + Rule
automation-no-rules = No rules yet.
automation-new-rule = New rule
automation-enabled = Activée
automation-rule-name = Rule name
automation-remove = Remove
automation-when = Quand
automation-then-run = alors exécuter
automation-no-macro = (no macro)
automation-macros = Macros
automation-add-macro = + Macro
automation-no-macros = No macros yet.
automation-new-macro = New macro
automation-macro-name = Macro name
automation-hotkey = Hotkey
automation-hotkey-placeholder = Ctrl+Shift+M
automation-run = Exécuter
automation-add-action = + Action…
automation-add-wait = + Wait
automation-repeat = Repeat
automation-variables = Variables du studio
automation-variables-about = Use {"{{"}name{"}}"} in any Text source — it updates live when a macro sets the value.
automation-var-name = name
automation-var-value = value
automation-set-var = Set
automation-trigger-scene = scene switches to
automation-trigger-stream = streaming
automation-trigger-recording = recording
automation-trigger-source-error = a source errors
automation-trigger-audio = audio level
automation-trigger-idle = system idle for
automation-trigger-focus = window focus is
automation-trigger-time = time of day
automation-trigger-file = file changes
automation-scene-name = scene name
automation-starts = starts
automation-stops = stops
automation-any-source = (any source)
automation-source-name = source name
automation-rises-above = rises above
automation-falls-below = falls below
automation-threshold = threshold in dB
automation-idle-seconds = idle seconds
automation-seconds-windows = s (Windows only)
automation-exe = executable name
automation-windows-only = (Windows only)
automation-time = time (HH:MM)
automation-file = file path
rundown-title = Conducteur de l’émission
rundown-about = An ordered list of steps — a scene and how long it holds. Advance by hand, or let it advance itself. Running the rundown switches scenes the ordinary way (undoable); it never edits your scenes.
rundown-start = Démarrer
rundown-next = Suivant ▸
rundown-stop = Arrêter
rundown-idle = À l’arrêt
rundown-next-up = Ensuite : { $name }
rundown-last-step = Last step
rundown-auto-advance = Advance automatically when a step's time runs out
rundown-empty = No steps yet.
rundown-add-step = + Étape
rundown-new-step = New step
rundown-step-name = Step name
rundown-step-scene = Scene
rundown-stay = (stay on this scene)
rundown-hold = Hold seconds
rundown-seconds = s
rundown-jump = Jump to this step
rundown-move-up = Move up
rundown-move-down = Move down
rundown-remove = Remove step
automation-layer = Couche
automation-layer-hint = Ne se déclenche que si cette couche est active (vide = toutes). Les couches sont persistantes : une touche de couche bascule et y reste (l’API globale de l’OS n’offre pas de couche maintenue).
automation-chord-hint = Une touche simple (Ctrl+Shift+M) ou un accord à deux frappes (Ctrl+K, 3). La deuxième touche n’est réservée que pendant l’accord.
panel-title = Panneau LAN et tally
panel-about = Serve a control page and a full-screen tally page to phones on your own network. Off by default; a password is required; it binds to this machine only unless you enable LAN. The page is built into the app — nothing is fetched from the internet, and it accepts only the same commands the app's own buttons do.
panel-enable = Servir le panneau
panel-port = Port
panel-lan = Allow other devices on my network (otherwise this machine only)
panel-password = Mot de passe
panel-show = Afficher
panel-hide = Masquer
panel-qr-alt = QR code for the control panel
panel-tally-hint = Tally page (open it on a spare phone; add ?scene=NAME to watch one scene):
panel-off-hint = Enable the panel and set a password to get a link and QR code.
panel-save = Enregistrer
osc-title = Surface de contrôle OSC
osc-about = TouchOSC-class controllers and lighting desks. Off by default; LAN-only, never the internet; it accepts only the same commands the app's own buttons do.
osc-enable = Écouter l’OSC
osc-addresses = /scene/switch "Live" · /transition · /record/start · /stream/start · /replay/save · /marker/add · /macro/run "Intro" · /mixer/vol "Mic" -6.0 · /mixer/mute "Mic" 1
ptz-title = Caméras PTZ
ptz-about = Pan, tilt and zoom cameras that speak VISCA over IP. LAN-only: the app talks to a camera only because you typed its address here — nothing is discovered. Hold a pad button to drive the head; releasing stops it.
ptz-camera = Caméra
ptz-none = (no cameras yet)
ptz-add-camera = + Camera
ptz-remove-camera = Remove camera
ptz-new-camera = New camera
ptz-camera-name = Camera name
ptz-host = Adresse
ptz-port = Port
ptz-speed = Vitesse
ptz-zoom = Zoom
ptz-zoom-in = Zoom in
ptz-zoom-out = Zoom out
ptz-move-up = Tilt up
ptz-move-down = Tilt down
ptz-move-left = Pan left
ptz-move-right = Pan right
ptz-move-upLeft = Up and left
ptz-move-upRight = Up and right
ptz-move-downLeft = Down and left
ptz-move-downRight = Down and right
ptz-move-stop = Stop
ptz-presets = Préréglages
ptz-preset-name = Preset name
ptz-slot = Slot
ptz-recall = Rappeler
ptz-store = Mémoriser
ptz-add-preset = + Preset
ptz-new-preset = New preset
ptz-remove-preset = Remove preset
ptz-scene-recalls = Per-scene recall
ptz-scene-recalls-about = When a scene goes on program, recall the preset bound to it.
ptz-scene = Scene
ptz-add-recall = + Scene recall
ptz-remove-recall = Remove scene recall
midi-title = Surface de contrôle MIDI
midi-about = Bind a pad, knob, or fader to a studio action. Press Learn, then touch the control. LED and motor-fader feedback mirrors what the studio is actually doing. No MIDI port is opened until you pick one, and a binding can only name a command the app's own buttons already use.
midi-input = Entrée
midi-output = Sortie (retour)
midi-none = (none)
midi-learn = Apprendre
midi-learning = Touch a control…
midi-empty = No bindings yet — pick an input, press Learn, and touch a pad.
midi-target = Action
midi-target-action = Action
midi-target-macro = Macro
midi-target-scene = Switch scene
midi-target-volume = Fader
midi-target-mute = Mute
midi-command = Command
midi-macro = Macro
midi-scene = Scene
midi-source = source name
midi-feedback = LED
midi-remove = Remove binding
panel-lan-warning = ⚠ Le trafic LAN n’est pas chiffré — le mot de passe circule dans l’URL en HTTP. À utiliser uniquement sur un réseau de confiance.
osc-lan-warning = ⚠ OSC n’a pas de mot de passe — tout appareil du réseau peut envoyer ces commandes. Mode LAN uniquement sur un réseau de confiance.

# System-stats HUD source (CAP-N14)
sources-badge-stats = Stats
sources-add-system-stats = Statistiques de performance (HUD)
sources-stats-title = Ajouter un HUD de performance
sources-stats-note = Affiche dans le programme les vrais chiffres mesurés du studio pour vos spectateurs — fps, CPU, mémoire, temps de rendu, images perdues et débit en direct. Le choix des lignes, la taille et la couleur se règlent dans les Propriétés de la source. L'utilisation GPU n'est pas affichée car elle n'est pas mesurée.
sources-stats-add = Ajouter le HUD de stats
properties-stats-show-fps = Afficher les FPS
properties-stats-show-cpu = Afficher le CPU
properties-stats-show-memory = Afficher la mémoire
properties-stats-show-render = Afficher le temps de rendu
properties-stats-show-dropped = Afficher les images perdues
properties-stats-show-bitrate = Afficher le débit
properties-stats-show-timecode = Afficher le timecode (LTC)
properties-stats-size = Taille (px)
properties-stats-note = Le HUD rend des libellés compacts universels (FPS, CPU, MEM, RENDER, DROPPED, BITRATE) directement dans le programme ; hors diffusion, la ligne de débit affiche « — ».

# Audio visualizer source (CAP-N15)
sources-badge-visualizer = Visualiseur
sources-add-visualizer = Visualiseur audio
sources-visualizer-title = Ajouter un visualiseur audio
sources-visualizer-style-label = Style
sources-visualizer-style-bars = Barres de spectre
sources-visualizer-style-scope = Oscilloscope
sources-visualizer-style-vu = Vumètres
sources-visualizer-target-label = Écoute
sources-visualizer-target-master = Mixage master
sources-visualizer-target-track = Piste { $n }
sources-visualizer-note = Dessine le signal réellement mixé (post-fader) — une source coupée reste plate, exactement comme elle sonne. Taille, couleur, nombre de barres et vitesse de chute se règlent dans les Propriétés de la source.
sources-visualizer-classic = Couleurs classiques
sources-visualizer-add = Ajouter le visualiseur
properties-vis-bands = Barres
properties-vis-decay = Vitesse de chute (dB/s)
properties-vis-peak-hold = Marqueurs de crête
properties-vis-missing-source = (source manquante)

# Speedrun split timer source (CAP-N18)
sources-badge-splits = Splits
sources-add-split-timer = Chronomètre de splits (speedrun)
sources-splits-title = Ajouter un chronomètre de splits
sources-splits-file-label = Fichier .lss LiveSplit
sources-splits-comparison-label = Comparer à
sources-splits-comparison-pb = Record personnel
sources-splits-comparison-best = Meilleurs segments
sources-splits-comparison-average = Moyenne
sources-splits-note = Le fichier est importé en lecture seule — rien n'y est jamais réécrit. Assignez les touches globales Split / Undo / Skip / Reset dans Réglages → Raccourcis. Les auto-splitters par mémoire de processus ne sont volontairement pas pris en charge.
sources-splits-add = Ajouter le chronomètre
properties-splits-size = Taille (px)
properties-splits-ahead = En avance
properties-splits-behind = En retard
properties-splits-gold = Or
properties-splits-split = Split
properties-splits-undo = Annuler
properties-splits-skip = Passer
properties-splits-reset = Réinitialiser
properties-splits-note = Les boutons pilotent le chronomètre en direct (les raccourcis globaux font de même depuis n'importe quelle app). La course n'est jamais écrite dans le fichier .lss.
hotkeys-split-split = Chrono splits : démarrer / split
hotkeys-split-undo = Chrono splits : annuler le split
hotkeys-split-skip = Chrono splits : passer le segment
hotkeys-split-reset = Chrono splits : réinitialiser
hotkey-audit-action-split-split = Split (chrono splits)
hotkey-audit-action-split-undo = Annuler le split
hotkey-audit-action-split-skip = Passer le segment
hotkey-audit-action-split-reset = Réinitialiser le chrono
hotkey-audit-feature-split-timer = Chrono de splits

# Media playlist source (CAP-N17)
sources-badge-playlist = Playlist
sources-add-playlist = Playlist média (sans coupure)
sources-playlist-title = Ajouter une playlist média
sources-playlist-files-label = Fichiers (un par ligne, lus de haut en bas)
sources-playlist-browse = Parcourir…
sources-playlist-loop = Boucle
sources-playlist-shuffle = Aléatoire (un tirage par démarrage ; en boucle, l'ordre se répète)
sources-playlist-hold-last = Conserver la dernière image à la fin
sources-playlist-note = Lit toute la liste rognée sans coupure via le composant ffmpeg étiqueté (formats wire uniquement — .frec et images passent par Média/Diaporama). Les éléments sont tous vidéo ou tous audio, jamais mélangés. Rognages, points de cue et variable « now playing » dans les Propriétés.
sources-playlist-add = Ajouter la playlist
properties-playlist-items = Éléments (lus de haut en bas)
properties-playlist-up = Monter
properties-playlist-down = Descendre
properties-playlist-remove = Retirer l'élément
properties-playlist-in = Début (s)
properties-playlist-out = Fin (s)
properties-playlist-cues = Cues (s, séparés par des virgules)
properties-playlist-add-item = + Ajouter un élément
properties-playlist-loop = Boucle
properties-playlist-shuffle = Aléatoire
properties-playlist-hold-last = Conserver la dernière image
properties-playlist-hw = Décodage matériel
properties-playlist-variable = Variable « now playing » (vide = désactivé)
properties-playlist-previous = ⏮ Précédent
properties-playlist-next = ⏭ Suivant
properties-playlist-note = Les boutons de cue et Suivant/Précédent pilotent la playlist EN DIRECT ; les modifications d'éléments s'appliquent avec Appliquer (la playlist redémarre). Placez {"{{"}yourVariable{"}}"} dans une source Texte pour afficher l'élément en cours.
hotkeys-playlist-next = Playlist : élément suivant
hotkeys-playlist-previous = Playlist : élément précédent
hotkey-audit-action-playlist-next = Playlist suivant
hotkey-audit-action-playlist-previous = Playlist précédent
hotkey-audit-feature-playlist = Playlist

# Instant replay source (CAP-N10)
sources-badge-replay = Replay
sources-add-replay = Replay instantané
sources-replay-title = Ajouter un replay instantané
sources-replay-seconds-label = Durée du roll (secondes)
sources-replay-speed-label = Vitesse
sources-replay-speed-full = 100 % (avec le son)
sources-replay-speed-half = Ralenti 50 % (muet)
sources-replay-speed-quarter = Ralenti 25 % (muet)
sources-replay-note = Reste transparent jusqu'au déclenchement. Armez le tampon de replay (Contrôles) et assignez la touche Roll — un roll capture les derniers instants du tampon, les joue dans le programme puis redevient transparent.
sources-replay-add = Ajouter le replay
properties-replay-roll = ⏵ Lancer le replay
properties-replay-note = Roll capture le tampon ARMÉ dans un clip et le joue à la vitesse choisie — recadencé, jamais interpolé. Le ralenti est muet par choix. Scrub et pause fonctionnent pendant la lecture ; à la fin la source redevient transparente.
hotkeys-replay-roll = Replay instantané : lancer
hotkey-audit-action-replay-roll = Lancer le replay

# Input overlay source (CAP-N13)
sources-badge-input = Entrée
sources-add-input-overlay = Overlay d'entrée (touches/manette)
sources-input-title = Ajouter un overlay d'entrée
sources-input-layout-label = Disposition
sources-input-layout-wasd = WASD + souris
sources-input-layout-keyboard = Clavier compact + souris
sources-input-layout-gamepad = Manette (deux sticks)
sources-input-layout-fightstick = Stick arcade
sources-input-color-label = Touches
sources-input-accent-label = Appuyé
sources-input-privacy-note = Confidentialité : l'entrée n'est lue que pendant que cette source est en direct dans une scène, et seules les touches fixes de la disposition sont interrogées — un simple « est-elle enfoncée ? » instantané, jamais un hook. Rien n'est journalisé, stocké ni envoyé nulle part ; le texte tapé n'est jamais capturé.
sources-input-os-note = L'état du clavier et de la souris n'est lu que sous Windows aujourd'hui — les autres systèmes dessinent les touches non enfoncées (dit honnêtement, jamais simulé). Les manettes fonctionnent partout via la bibliothèque gilrs ; la première manette connectée est dessinée, et sans manette la disposition reste non enfoncée.
sources-input-add = Ajouter l'overlay d'entrée

# Cursor highlight & click effects (CAP-N19)
filters-cursorfx-header = Effets du curseur
filters-cursorfx-hint = Sous Windows (qui dessine lui-même le curseur), ils sont peints directement dans la capture et apparaissent donc dans les enregistrements et les streams. macOS et Linux composent le curseur côté système : ces effets sont donc réservés à Windows. Les changements s'appliquent en direct.
filters-cursorfx-halo = Halo du curseur
filters-cursorfx-halo-color = Couleur
filters-cursorfx-halo-radius = Rayon (px)
filters-cursorfx-ripples = Ondes de clic
filters-cursorfx-left-color = Clic gauche
filters-cursorfx-right-color = Clic droit
filters-cursorfx-keystrokes = Affichage des touches
filters-cursorfx-keystrokes-hint = Affiche un jeu de touches fixe (lettres, chiffres, modificateurs, flèches) près du curseur tant qu'elles sont enfoncées. Les touches ne sont lues que lorsque cette option est active, dessinées directement dans l'image, et jamais enregistrées ni journalisées.

# Title & scoreboard designer source (CAP-N16)
sources-badge-title = Titre
sources-add-title = Titre / Tableau de score
sources-title-title = Ajouter un titre
sources-title-template-label = Partir de
sources-title-template-lower-third = Bandeau bas (barre + nom + sous-titre)
sources-title-template-scoreboard = Tableau de score (plaque + 4 cases)
sources-title-template-blank = Toile vide
sources-title-width-label = Largeur de la toile
sources-title-height-label = Hauteur de la toile
sources-title-template-name = Nom
sources-title-template-subtitle = Titre
sources-title-template-home = DOMICILE
sources-title-template-away = VISITEUR
sources-title-note = Titres en couches (texte / image / boîte) avec animation d'entrée/sortie, composés en local — pas de source navigateur. Les couches, les liaisons aux fichiers et {"{{"}variables{"}}"} et les contrôles en direct sont dans les Propriétés de la source.
sources-title-add = Ajouter le titre
properties-title-layers = Couches (dessinées dans l'ordre — les lignes suivantes passent dessus)
properties-title-kind-text = Texte
properties-title-kind-image = Image
properties-title-kind-rect = Boîte
properties-title-x = X
properties-title-y = Y
properties-title-outline = Contour (px)
properties-title-outline-color = Contour
properties-title-shadow = Ombre
properties-title-animation = Animation entrée/sortie
properties-title-anim-none = Aucune (coupe)
properties-title-anim-fade = Fondu
properties-title-anim-slide-left = Glisser vers la gauche
properties-title-anim-slide-up = Glisser vers le haut
properties-title-anim-wipe = Balayage
properties-title-duration = Durée (ms)
properties-title-fire-in = ▶ Lancer l'entrée
properties-title-fire-out = ◼ Lancer la sortie
properties-title-set-live = Envoyer en direct
properties-title-set-live-note = Pousse ce texte dans le titre EN DIRECT maintenant — sans Appliquer, sans redémarrage
properties-title-up = Monter la couche
properties-title-down = Descendre la couche
properties-title-remove = Supprimer la couche
properties-title-add-text = + Texte
properties-title-add-image = + Image
properties-title-add-rect = + Boîte
properties-title-note = Lancer l'entrée/sortie et « Envoyer en direct » pilotent le titre EN COURS ; les modifications de couches s'appliquent avec Appliquer (le titre redémarre et rejoue son entrée). Les cases de texte peuvent se lier à un fichier surveillé (cellule CSV / valeur JSON / fichier entier) et interpoler {"{{"}variables{"}}"} — « Envoyer en direct » l'emporte sur les deux.

# LAN ingest source (CAP-N11)
sources-badge-lan-ingest = LAN
sources-add-lan-ingest = Ingest LAN (écouteur SRT/RTMP)
sources-lan-title = Ajouter un écouteur d'ingest LAN
sources-lan-protocol-label = Protocole
sources-lan-protocol-srt = SRT (chiffrable — recommandé)
sources-lan-protocol-rtmp = RTMP (aucune authentification)
sources-lan-port-label = Port (1024–65535)
sources-lan-passphrase-label = Phrase secrète (vide = ouvert)
sources-lan-passphrase-hint = Les phrases secrètes SRT font 10 à 79 caractères ; l'émetteur doit utiliser la même.
sources-lan-open-warning = Sans phrase secrète : n'importe qui sur ce réseau peut alimenter cette source, sans chiffrement. Définissez-en une sauf si le réseau n'appartient qu'à vous.
sources-lan-rtmp-warning = RTMP n'a aucune authentification — n'importe qui sur ce réseau peut envoyer vers ce port. Préférez SRT avec une phrase secrète.
sources-lan-url-label = Pointez l'app de l'émetteur vers
sources-lan-qr-aria = Code QR de l'URL d'ingest
sources-lan-note = LAN uniquement : écoute sur l'adresse locale de cette machine, seulement tant que la source existe, et ne touche jamais Internet — rien ne quitte la machine tant qu'un émetteur de votre réseau n'envoie pas en premier. Le décodage passe par le composant ffmpeg clairement étiqueté. Le canevas affiche cette URL jusqu'à la connexion d'un émetteur.
sources-lan-add = Commencer l'écoute
properties-lan-note = Appliquer un changement de protocole, de port ou de phrase secrète redémarre l'écouteur — l'émetteur doit se reconnecter. Le flux est ajusté sur un canevas 1920×1080.

# Freally Link source & output (CAP-N12)
sources-badge-link = Lien
sources-add-freally-link = Freally Link (autre instance)
sources-link-title = Ajouter un Freally Link
sources-link-about = Reçoit le programme d'une autre instance de Freally Capture — vidéo et audio master — via votre propre réseau. Activez d'abord « Sortie Freally Link » sur l'instance émettrice. v1 diffuse du motion-JPEG en TCP : parfait en LAN filaire ou bon Wi-Fi, honnête sur la bande passante des liaisons faibles.
sources-link-scan = Scanner le réseau local
sources-link-scanning = Recherche…
sources-link-none = Aucune sortie Freally Link trouvée. Activez « Sortie Freally Link » sur l'autre instance (Contrôles → Panneau LAN) ou saisissez son adresse ci-dessous.
sources-link-host = Adresse
sources-link-port = Port
sources-link-key = Clé d'appairage
sources-link-key-hint = La clé des réglages « Sortie Freally Link » de l'émetteur — sans elle, l'émetteur ne sert pas la moindre image.
sources-link-add = Ajouter le lien
properties-link-note = Sans connexion, la source affiche un écran « connexion » et réessaie d'elle-même avec temporisation croissante — elle ne fige jamais sur une image obsolète. Un récepteur par émetteur ; un émetteur occupé est retenté poliment.
link-title = Sortie Freally Link
link-about = Partagez le programme de cette instance — vidéo et audio master — avec UNE seule autre instance de Freally Capture sur votre propre réseau ; il y apparaît comme source « Freally Link » (streaming à deux PC, moniteurs d'appoint). Désactivé par défaut ; rien ne s'annonce ni n'écoute avant l'activation. v1 diffuse du motion-JPEG + audio non compressé en TCP — conçu pour un LAN filaire ou un bon Wi-Fi, jamais pour Internet.
link-enable = Partager le programme sur mon réseau
link-name = Nom de l'instance
link-key = Clé d'appairage
link-key-hint = Au moins 8 caractères — les récepteurs doivent saisir cette clé avant qu'une seule image ne soit servie.
link-lan-warning = ⚠ Les récepteurs doivent présenter la clé d'appairage avant de recevoir quoi que ce soit, mais le flux lui-même n'est pas chiffré en v1 — à n'utiliser que sur un réseau de confiance.
link-serving = Les récepteurs trouvent cette instance avec « Scanner le réseau local » ou l'ajoutent manuellement à :
link-off-hint = Activez le partage pour ouvrir le port et annoncer cette instance aux scans du réseau local.

# In-app menu bar (OBS-style chrome)
menu-bar-label = Menu de l'application
menu-file = Fichier
menu-edit = Édition
menu-view = Affichage
menu-docks = Docks
menu-profile = Profil
menu-collection = Collection de scènes
menu-tools = Outils
menu-help = Aide
menu-rename = Renommer
menu-remove = Supprimer
menu-import = Importer
menu-export = Exporter
menu-file-show-recordings = Afficher les enregistrements
menu-file-remux = Remux vers MP4…
menu-file-settings = Paramètres…
menu-file-show-settings-folder = Afficher le dossier des paramètres
menu-file-exit = Quitter
menu-edit-undo = Annuler
menu-edit-redo = Rétablir
menu-edit-history = Historique des modifications…
menu-edit-copy-transform = Copier la transformation
menu-edit-paste-transform = Coller la transformation
menu-edit-copy-filters = Copier les filtres
menu-edit-paste-filters = Coller les filtres
menu-edit-transform = Transformation…
menu-edit-lock-preview = Verrouiller l'aperçu
menu-view-fullscreen = Interface en plein écran
menu-stats-dock = Panneau de statistiques
menu-view-multiview = Moniteur multiview…
menu-view-projectors = Projecteurs…
menu-view-source-health = Santé des sources…
menu-view-still = Capturer une image
menu-docks-browser = Docks de navigateur…
menu-docks-lock = Verrouiller les docks
menu-docks-reset = Réinitialiser la disposition des docks
menu-profile-manage = Gérer les profils…
menu-collection-manage = Gérer les collections de scènes…
menu-collection-import-obs = Importer depuis OBS…
menu-collection-missing = Vérifier les fichiers manquants…
menu-collection-clear = Effacer l'historique…
menu-collection-clear-confirm = Supprimer définitivement ces collections de scènes et leurs fichiers ? { $names } — la collection active « { $active } » est conservée. Cette action est irréversible.
menu-tools-wizard = Lancer l'assistant de configuration
menu-tools-wizard-title = L'assistant de configuration s'exécute au premier lancement ; il n'est pas encore possible de le relancer.
menu-tools-automation = Règles d'automatisation et macros…
menu-tools-rundown = Afficher le conducteur…
menu-tools-hotkeys = Carte des raccourcis…
menu-tools-av-sync = Calibrage de synchro A/V…
menu-tools-scripts = Scripts Lua…
menu-tools-components = Composants…
menu-tools-midi = Contrôle MIDI…
menu-tools-ptz = Caméras PTZ…
menu-tools-remote = API de contrôle à distance…
menu-tools-panel = Panneau LAN et tally…
menu-help-portal = Portail d'aide
menu-help-website = Visiter le site web
menu-help-discord = Rejoindre le serveur Discord
menu-help-bug = Signaler un bug…
menu-help-updates = Vérifier les mises à jour…
menu-help-whats-new = Nouveautés
menu-help-about = À propos…

# --- OBS-style Settings modal (obs-chrome): sidebar categories, OK/Cancel/Apply, hotkey pool, meter colors ---
settings-categories = Catégories de paramètres
settings-cat-general = Général
settings-cat-appearance = Apparence
settings-cat-streaming = Diffusion
settings-cat-output = Sortie
settings-cat-replay = Relecture
settings-cat-hotkeys = Raccourcis
settings-cat-network = Réseau
settings-cat-accessibility = Accessibilité
settings-cat-about = À propos
settings-ok = OK
settings-cancel = Annuler
settings-apply = Appliquer
settings-save = Enregistrer
settings-loading = Chargement des paramètres…
settings-hotkeys-filter = Filtrer les raccourcis
settings-hotkeys-filter-placeholder = Saisissez pour filtrer les actions ou les touches…
settings-hotkeys-no-match = Aucun raccourci ne correspond à “{ $query }”.
settings-hotkey-none = Aucun
settings-hotkey-group-ctrl = Ctrl + touche
settings-hotkey-group-ctrl-shift = Ctrl + Shift + touche
settings-hotkey-group-ctrl-alt = Ctrl + Alt + touche
settings-hotkey-group-function = Touches de fonction
settings-hotkey-group-numpad = Pavé numérique
settings-panic-section = Écran de panique
settings-meter-section = Vumètres du mixeur
settings-meter-note = Les couleurs que parcourent les vumètres du mixeur audio, du silence à la saturation. Le préréglage adapté au daltonisme utilise un dégradé bleu → orange qui reste lisible avec une déficience rouge-vert.
settings-meter-preset = Couleurs du vumètre
settings-meter-preset-default = Vert / jaune / rouge
settings-meter-preset-colorblind = Adapté au daltonisme (bleu / orange)
settings-meter-preset-custom = Personnalisé
settings-meter-low = Normal
settings-meter-mid = Fort
settings-meter-high = Saturation
settings-meter-preview = Aperçu

# --- CAP-N: What's New, blur/pixelate/freeze filters, 3D transform, clone, Downstream Keyers ---
whats-new-title = Nouveautés
whats-new-loading = Chargement des notes de version…
whats-new-version = Nouveautés de la version { $version }
whats-new-empty = Aucune note de version pour cette version.
filters-name-directional-blur = Flou directionnel
filters-name-radial-blur = Flou radial
filters-name-zoom-blur = Flou de zoom
filters-name-pixelate = Pixelliser
filters-angle = Angle (°)
filters-center-x = Centre X
filters-center-y = Centre Y
filters-block-size = Taille de bloc (px)
filters-name-freeze = Figer
filters-freeze-hint = Une fois activée, cette source conserve sa dernière image — le programme, l'aperçu, l'enregistrement et le flux se figent tous ensemble. Basculez ce filtre pour figer ou libérer.
transform-3d = Inclinaison 3D
transform-rotation-x = Inclinaison X (°)
transform-rotation-y = Inclinaison Y (°)
transform-perspective = Perspective
transform-reveal = Afficher/masquer
transform-reveal-ms = Fondu d'apparition (ms)
sources-clone-title = Cloner (même flux, filtres propres)
sources-clone-item = Cloner { $name }
menu-tools-downstream = Incrustations de sortie…
menu-tools-transition-rules = Règles de transition…
dsk-title = Incrustations de sortie
dsk-hint = Superpositions composées sur la sortie programme — au-dessus de chaque scène, elles restent en place quand vous changez de scène (un logo, un badge EN DIRECT, un bandeau). Le haut de la liste s'affiche au premier plan.
dsk-empty = Aucune incrustation pour l'instant — ajoutez une source pour l'incruster sur chaque scène.
dsk-enable = Activer cette incrustation
dsk-move-up = Monter (au premier plan)
dsk-move-down = Descendre
dsk-remove = Supprimer l'incrustation
dsk-opacity = Opacité
dsk-x = X (px)
dsk-y = Y (px)
dsk-scale = Échelle
dsk-add = + Ajouter une incrustation
transition-rules-title = Règles de transition
transition-rules-hint = Donnez à une paire de scènes sa propre transition. Quand vous passez de la première scène à la seconde, ce type et cette durée sont utilisés au lieu de ceux par défaut (une règle Stinger/Image utilise toujours le fichier défini dans les contrôles de transition).
transition-rules-empty = Aucune règle pour l'instant — chaque paire de scènes utilise la transition par défaut.
transition-rules-from = De
transition-rules-to = À
transition-rules-kind = Transition
transition-rules-duration = Durée (ms)
transition-rules-add = Ajouter une règle
transition-rules-remove = Supprimer la règle

# --- Telestrator (CAP-N57) ---
telestrator-group = Telestrator
telestrator-draw = Dessiner
telestrator-tool-pen = Stylo
telestrator-tool-highlight = Surligneur
telestrator-tool-arrow = Flèche
telestrator-tool-ellipse = Ellipse
telestrator-color = Couleur
telestrator-width = Épaisseur
telestrator-whiteboard = Mode tableau blanc
telestrator-persist = Conserver
telestrator-fade = Estomper
telestrator-undo = Annuler la dernière marque
telestrator-clear = Effacer les marques
hotkeys-telestrator-clear = Telestrator : effacer les marques

# --- Teleprompter (CAP-N58) ---
teleprompter-title = Prompteur
teleprompter-loading = Chargement…
teleprompter-empty = Aucun script — ajoutez-en un dans le panneau du prompteur.
teleprompter-script = Script
teleprompter-script-placeholder = Saisissez ou collez votre script…
teleprompter-top = Début
teleprompter-slower = Plus lent
teleprompter-play = Lecture
teleprompter-pause = Pause
teleprompter-faster = Plus rapide
teleprompter-step-back = Reculer
teleprompter-step-forward = Avancer
teleprompter-est-time = Temps de lecture
teleprompter-caesura-hint = Tapez -- pour une pause
teleprompter-caesura-pause = Pause de césure — Tapez -- pour une pause
teleprompter-countdown = Démarrer le compte à rebours
teleprompter-countdown-secs = Compte à rebours (secondes)
teleprompter-speed = Vitesse (caractères/s)
teleprompter-speed-bpm = Vitesse (BPM)
teleprompter-bpm-mode = Mode BPM (chant)
teleprompter-font = Taille de police
teleprompter-mirror = Miroir (verre)
teleprompter-open-projector = Ouvrir le projecteur
teleprompter-preview = Aperçu
teleprompter-remote-hint = Contrôlez le défilement via un raccourci, le MIDI ou le panneau LAN lorsque ceci est fermé.
teleprompter-read-aloud = Lire à voix haute avec la synthèse vocale du système
menu-tools-teleprompter = Prompteur
hotkeys-teleprompter-toggle = Prompteur : lecture / pause

# --- Remote guests: green room / cues / QoS / auto-grid (CAP-N54–N56, N59) ---
remote-hosting-count = Hébergement de { $count } invité(s)
remote-green-room-default = Salle d'attente
remote-green-room-default-title = Les nouveaux invités patientent en salle d'attente jusqu'à ce que vous les placiez
remote-auto-grid = Grille auto
remote-auto-grid-title = Garder les invités en grille à mesure qu'ils arrivent et partent
remote-arrange-grid = Organiser la grille
remote-arrange-grid-title = Réorganiser maintenant les invités placés en grille
remote-green-room-monitor = Aperçu de la salle d'attente
remote-tech-cam-ok = Caméra ✓
remote-tech-cam-no = Pas de caméra
remote-tech-mic-ok = Micro ✓
remote-tech-mic-no = Pas de micro
remote-seat-on-air = Mettre à l'antenne
remote-cues-label = Signaux
remote-cue = Signal
remote-cue-thirty = 30 secondes
remote-cue-wrap = Concluez
remote-cue-next = C'est bientôt à vous
remote-cue-speak = Parlez plus fort
remote-qos-good = Bonne connexion
remote-qos-fair = Connexion moyenne
remote-qos-poor = Mauvaise connexion
remote-green-room-guest = Vous êtes en salle d'attente — l'hôte vous mettra à l'antenne sous peu.

# --- Hotkey audit — Phase 7 actions ---
hotkey-audit-action-telestrator-clear = Telestrator : effacer les marques
hotkey-audit-action-teleprompter-toggle = Prompteur : lecture / pause
hotkey-audit-feature-telestrator = Telestrator
hotkey-audit-feature-teleprompter = Prompteur

# V1-C — Starting Soon countdown slate
sources-add-starting-soon = Bientôt en direct…
sources-starting-soon-title = Bientôt en direct
sources-starting-soon-default = Bientôt en direct
sources-starting-soon-message = Message
sources-starting-soon-minutes = Minutes
sources-starting-soon-hours = Heures
sources-starting-soon-start-at = Commence à
sources-starting-soon-music = Musique de fond…
sources-starting-soon-music-name = Musique de fond
sources-starting-soon-background = Arrière-plan
sources-starting-soon-note = Un compte à rebours en plein écran qui clignote en rouge et s'arrête à zéro — effacez-le et basculez vers votre scène en direct manuellement quand vous êtes prêt.
sources-starting-soon-add = Ajouter
sources-slate-solid = Couleur unie
sources-slate-gradient = Dégradé
sources-slate-transparent = Transparent
sources-slate-image = Image
sources-slate-file = Image / Vidéo / GIF
sources-slate-browse = Parcourir…
sources-starting-soon-choose-image = Choisir une image…
sources-slate-media-note = Les images fixes sont intégrées ici. Pour une vidéo ou un GIF en fond en boucle, choisissez « Transparent » et définissez l'arrière-plan de la scène (le 🖼 dans la barre des scènes) — le compte à rebours se place au-dessus.
properties-timer-slate = Écran « Bientôt en direct »
properties-timer-slate-off = Désactivé (texte en ligne)
properties-timer-message = Message
properties-timer-slate-color = Couleur de l'écran
properties-timer-slate-from = De
properties-timer-slate-to = À
properties-timer-slate-note = Transparent laisse voir une image, une vidéo ou un fond de scène sous l'écran.

# V1-D: Social & channels bar source
sources-badge-social = Social
sources-add-social-bar = Social & Channels Bar
sources-social-title = Add a Social Bar
sources-social-add = Add social bar
sources-social-default-header = Follow me
sources-social-header = Header (blank = none)
sources-social-header-placeholder = Follow me
sources-social-size = Size (px)
sources-social-text-color = Text
sources-social-bg-color = Panel
sources-social-opacity = Panel opacity
sources-social-font = Font family (blank = default)
sources-social-font-placeholder = e.g. Inter, Arial
sources-social-accounts = Accounts (one row each — blank handles are skipped)
sources-social-empty = No accounts yet — add one below.
sources-social-platform = Platform
sources-social-custom = Custom
sources-social-handle = Handle
sources-social-handle-placeholder = @yourhandle
sources-social-custom-label = Label (e.g. Website)
sources-social-custom-color = Colour
sources-social-add-row = + Account
sources-social-up = Move account up
sources-social-down = Move account down
sources-social-remove = Remove account
sources-social-note = A generated panel drawn locally — no logos are fetched or embedded (a coloured badge marks each platform), nothing is read off disk, and nothing touches the network. Rows with a blank handle are skipped.

# CAP-N77: Browser source
sources-badge-browser = Navigateur
sources-add-browser = Navigateur (page web)
sources-browser-title = Ajouter une source Navigateur
sources-browser-add = Ajouter la source navigateur
sources-browser-url = URL de la page (http:// ou https://)
sources-browser-url-invalid = Saisissez une URL http:// ou https:// — les fichiers locaux passent par les sources Média ou Image.
sources-browser-width = Largeur (px)
sources-browser-height = Hauteur (px)
sources-browser-fps = FPS
sources-browser-transparent = Fond de page transparent (l'alpha est conservé)
sources-browser-note = Rend les pages http/https hors écran via le composant à la demande du runtime navigateur — jamais embarqué, jamais dans le processus. Les fichiers locaux passent par Média/Image.
sources-browser-component-missing = Nécessite le composant Browser Runtime — installez-le depuis Outils → Composants.
sources-browser-component-unsupported = CEF ne publie pas de build Browser Runtime pour cette plateforme ; cette source ne peut donc pas s’afficher ici.
sources-browser-component-installing = Installation du composant Browser Runtime… cette source s’affichera une fois terminée.
sources-browser-component-error = Le composant Browser Runtime n’a pas pu être installé : { $message }

# Shown when a dialog or dock hits a render error (ErrorBoundary).
panel-error-title = Ce panneau s'est arrêté
panel-error-hint = L'enregistrement et la diffusion continuent. Fermez puis rouvrez.

# Settings ▸ Accessibility (2026-12-05)
settings-accessibility-hint = Les couleurs porteuses de sens sont repeintes selon le mode choisi ; chaque sens est aussi donné par un mot ou un signe.
settings-color-vision = Vision des couleurs
settings-color-vision-none = Standard
settings-color-vision-red-green = Rouge-vert
settings-color-vision-blue-yellow = Bleu-jaune
settings-color-vision-mono = Monochrome
settings-contrast = Contraste
settings-contrast-system = Comme le système
settings-contrast-normal = Normal
settings-contrast-high = Élevé
settings-motion = Mouvement
settings-motion-system = Comme le système
settings-motion-on = Réduit
settings-motion-off = Complet
settings-text-size = Taille du texte
