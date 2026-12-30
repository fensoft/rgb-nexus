use std::{cell::RefCell, collections::HashMap, sync::OnceLock};
type Pack = HashMap<&'static str, &'static str>;
fn tools() -> [&'static [&'static str]; 8] {
    [
        &[include_str!("../../../../assets/locales/modes.txt")],
        &[
            include_str!("../../../../assets/locales/automation.txt"),
            include_str!("../../../../assets/locales/automation-west.txt"),
            include_str!("../../../../assets/locales/automation-east.txt"),
            include_str!("../../../../assets/locales/automation-world.txt"),
        ],
        &[
            include_str!("../../../../assets/locales/layout-tools.txt"),
            include_str!("../../../../assets/locales/layout-west.txt"),
            include_str!("../../../../assets/locales/layout-east.txt"),
            include_str!("../../../../assets/locales/layout-world.txt"),
        ],
        &[
            include_str!("../../../../assets/locales/compositor.txt"),
            include_str!("../../../../assets/locales/compositor-west.txt"),
            include_str!("../../../../assets/locales/compositor-east.txt"),
            include_str!("../../../../assets/locales/compositor-world.txt"),
        ],
        &[include_str!("../../../../assets/locales/script-layers.txt")],
        &[include_str!("../../../../assets/locales/reactions.txt")],
        &[
            include_str!("../../../../assets/locales/typing-presets.txt"),
            include_str!("../../../../assets/locales/typing-presets-west.txt"),
            include_str!("../../../../assets/locales/typing-presets-east.txt"),
            include_str!("../../../../assets/locales/typing-presets-world.txt"),
        ],
        &[
            include_str!("../../../../assets/locales/interactive.txt"),
            include_str!("../../../../assets/locales/interactive-west.txt"),
            include_str!("../../../../assets/locales/interactive-east.txt"),
            include_str!("../../../../assets/locales/interactive-world.txt"),
        ],
    ]
}
fn packs() -> &'static HashMap<&'static str, Pack> {
    static DATA: OnceLock<HashMap<&str, Pack>> = OnceLock::new();
    DATA.get_or_init(||{
 let mut lines=include_str!("../../../../assets/locales/translations.txt").lines();
 let keys:Vec<_>=lines.next().unwrap().split('|').skip(1).collect();
 let mut all=HashMap::new();
 for line in lines{let mut fields=line.split('|');let id=fields.next().unwrap();all.insert(id,keys.iter().copied().zip(fields).collect::<Pack>());}
 for pack in all.values_mut(){pack.insert("Entrées / Jeux",pack["Jeux"]);}
 all.get_mut("en").unwrap().extend([
 ("Plus tard","Later"),
 ("Autoriser le contrôle RGB sur Mac","Allow RGB control on Mac"),
 ("macOS bloque le contrôle RGB de certains claviers et souris sans cette autorisation.","macOS requires this permission to control lighting on some keyboards and mice."),
 ("1. Ouvre Réglages Système → Confidentialité et sécurité → Surveillance de l’entrée.","1. Open System Settings → Privacy & Security → Input Monitoring."),
 ("2. Active RGB Nexus Studio (ou nexus-studio). Si nécessaire, ajoute-le avec le bouton +.","2. Enable RGB Nexus Studio (or nexus-studio). If it’s missing, add it with the + button."),
 ("3. Quitte complètement Studio depuis la barre des menus, puis relance-le.","3. Quit Studio from the menu bar, then reopen it."),
 ("Ouvre les Réglages Système manuellement.","Open System Settings manually."),
 ("Catalogue RGB","RGB catalog"),("‹  Retour aux entrées","‹  Back to inputs"),
 ("Jeu ou API RGB","Game or RGB API"),("Compatibilité du jeu","Game compatibility"),
 ("Documenté","Documented"),("Historique","Historical"),("Mod requis","Mod required"),
 ("Répertorié","Listed only"),("Annoncé","Announced"),("Non vérifié","Unverified"),
 ("Non vérifié ne signifie pas incompatible.","Unverified does not mean incompatible."),
 ("Essaie un titre ou une API comme Chroma.","Try a title or an API such as Chroma."),
 ("Sources du 16/12/2026 · Intégrations documentées, non testées dans Studio.","Sources checked 16 Dec 2026 · Documented integrations, not tested in Studio."),
 ("Calque par défaut","Default layer"),("Calque personnalisé","Custom layer"),
 ("Mode de calque","Layer mode"),
 ("Par défaut : un effet et une réaction de frappe facultative.","Default: one effect and an optional typing reaction."),
 ("Personnalisé : répartissez jusqu’à 16 calques sur vos zones.","Custom: combine up to 16 layers across zones."),
 ("Sauvegarde du profil","Profile backup"),
 ("Effets, favoris, dispositions et sorties. Les connexions et extensions restent locales.","Effects, favorites, layouts and outputs. Connections and plugins stay local."),
 ("Créé par Fensoft","Created by Fensoft"),("À propos de RGB Nexus","About RGB Nexus"),
 ("Classique","Classic"),("Réactif","Reactive"),("Filtres","Filters"),("Fixe","Solid"),
 ("Entrée réactive","Reactive input"),("Clavier","Keyboard"),("Souris","Mouse"),("Capteur","Sensor"),
 ("Jeu","Game"),("Événement","Event"),("Moteur","Engine"),("Natif","Native"),
 ("Réinitialiser les filtres","Reset filters"),("Fermer les filtres","Done"),
 ("Rendu natif Rust","Native Rust rendering"),("Sans QuickJS, précalcul ni cache de boucle","No QuickJS, precomputation or loop cache"),
 ("Précalcul","Precomputation"),("simulées","simulated"),("Précalcul en attente","Precomputation queued"),("Précalcul interrompu","Precomputation interrupted"),("Précalcul indisponible","Precomputation unavailable"),
 ("Tableaux locaux vérifiés","Reviewed local arrays"),("Matrices locales vérifiées","Reviewed local grids"),("Fonctions locales vérifiées","Reviewed local functions"),("Paramètres locaux vérifiés","Reviewed local parameters"),("Objets locaux vérifiés","Reviewed local objects"),("Écouteur jamais activé","Unused event listener"),("Animation autonome","Autonomous animation"),("Interaction et horloge","Interaction and clock"),
 ("Accès moteur non vérifié","Unverified engine access"),
 ("Interaction/capteur","Interaction/sensor"),("Visuel","Visual"),("Capteurs","Sensors"),
 ("Objet global ambigu","Ambiguous global object"),("Propriété globale dynamique","Dynamic global property"),("Index ou clé non vérifié","Unverified index or key"),("Accès global non vérifié","Unverified global access"),
 ("Calcul en temps réel · CPU sollicité","Real-time rendering · CPU in use"),("Capture de la boucle","Recording loop"),("Vérification de la boucle","Checking loop"),("Boucle validée · deux passages","Verified loop · two passes"),("Raccord approximatif","Approximate seam"),
 ("Boucle","Loop"),("Lecture","Playback"),("Capture réduite · mémoire","Memory-limited capture"),("Audio ou capteurs","Audio or sensors"),("Accès dynamique non vérifiable","Unverified dynamic access"),("Horloge externe","External clock"),
 ("Points LED modifiés","LED points changed"),("Paramètres modifiés","Parameters changed"),("Révision modifiée","Revision changed"),("Mémoire ou points insuffisants","Insufficient memory or sites"),("Séquence trop courte","Sequence too short"),("Script indisponible","Script unavailable"),("Erreur QuickJS","QuickJS error"),
 ("Bibliothèque modifiée · réessaie","Library changed · try again"),("Taille du X51","Use X51 size"),
 ("Propriétés","Properties"),
 ("Appareils","Devices"),
 ("Rubans","Strips"),
 ("Bureau 2D","Desk"),
 ("Dispositions","Layouts"),
 ("Plan de travail","Desktop"),
 ("Contour","Outline"),
 ("Écran","Screen"),
 ("Repère","Show"),
 ("Largeur × profondeur (mm)","Width × depth (mm)"),
 ("Largeur × hauteur (mm)","Width × height (mm)"),
 ("Glisse l’écran sur la scène.","Drag the monitor on the canvas."),
 ("Importer une image","Import image"),
 ("Retirer","Remove"),
 ("Image invalide (PNG ou JPEG)","Invalid image (PNG or JPEG)"),
 ("Appareil verrouillé","Device locked"),
 ("Confirmer la suppression","Confirm removal"),
 ("Masquer conserve l’éclairage.","Hiding keeps the lights on."),
 ("Afficher","Show"),
 ("Masquer","Hide"),
 ("Sélection","Selection"),
 ("Flèches","Arrows"),
 ("Tout","All"),
 ("Aucune","None"),
 ("Ctrl + geste : ajouter ou retirer","Ctrl + gesture: add or remove"),
 ("Peinture","Paint"),
 ("Pinceau","Brush"),
 ("Gomme","Eraser"),
 ("Pipette","Pick"),
 ("Remplir","Fill"),
 ("Effacer","Clear"),
 ("Zones enregistrées","Saved zones"),
 ("Nom de la zone","Zone name"),
 ("Créer","Create"),
 ("Actualiser","Update"),
 ("Supprimer","Delete"),
 ("Aucune zone","No zones"),
 ("Sélectionne des LED sur la scène.","Select LEDs on the canvas."),
 ("Format : #RRGGBB","Format: #RRGGBB"),
 ("Touches indisponibles","Keys unavailable"),
 ("Mes dispositions","My layouts"),
 ("Aucune disposition enregistrée","No saved layouts"),
 ("Préréglages","Presets"),
 ("Choisir un preset…","Choose a preset…"),("Rechercher un effet ou un profil","Search effects or profiles"),
 ("Effet précédent","Previous effect"),("Effet indisponible","Effect unavailable"),
 ("Inverser le sens","Reverse direction"),
 ("Précédent","Previous"),("Suivant","Next"),("Gauche","Left"),("Inverser","Reverse"),("Droite","Right"),
 ("Bureau","Office"),
 ("Enregistrer sous…","Save as…"),
 ("Renommer","Rename"),
 ("Dupliquer","Duplicate"),
 ("Remplacer","Replace"),
 ("Importer","Import"),
 ("Exporter","Export"),
 ("Nom de la disposition","Layout name"),
 ("Annuler","Cancel"),
 ("Enregistrer","Save"),
 ("Remplacer la disposition ?","Replace layout?"),
 ("Supprimer la disposition ?","Delete layout?"),
 ("Nom vide ou déjà utilisé","Empty or duplicate name"),
 ("Bibliothèque illisible","Cannot read library"),
 ("Disposition invalide","Invalid layout"),
 ("Import impossible","Import failed"),
 ("Export impossible","Export failed"),
 ("Disposition exportée","Layout exported"),
 ("Fichier protégé","Protected file"),
 ("Disposition actuelle","Current layout"),
 ("Revenir à la disposition précédente","Restore previous layout"),
 ("Clic : charger · Ctrl : sélectionner","Click: load · Ctrl: select"),
 ("Bibliothèque pleine","Library full"),
 ("Tracé du ruban","Strip path"),
 ("Sélectionne un ruban.","Select a strip."),
 ("Convertir en ruban","Convert to strip"),
 ("Ruban verrouillé","Strip locked"),
 ("Tracé libre","Free path"),
 ("Cercle","Circle"),
 ("Forme en U","U shape"),
 ("Forme en L","L shape"),
 ("Entourer l’écran","Surround screen"),
 ("Sens inversé","Reverse direction"),
 ("Première LED","First LED"),
 ("Position de la LED","LED position"),
 ("Points de contrôle","Control points"),
 ("Ajouter","Add"),
 ("Fermer le tracé","Close path"),
 ("Glisse un point pour le déplacer.","Drag a point to move it."),
 ("Ctrl + clic : insérer un point","Ctrl + click: insert a point"),
 ("Choisis un tracé pour le modifier.","Choose a path to edit it."),
 ("Ajuster","Fit"),("Plein écran","Fullscreen"),("Quitter · Esc","Exit · Esc"),("Aimant","Snap"),("Halos","Glow"),("Fond","Backdrop"),("périphériques","devices"),("sélectionnés","selected"),("Verrouiller","Lock"),("Déverrouiller","Unlock"),("Identifier","Identify"),("Grouper","Group"),("Dissocier","Ungroup"),("Position et dimensions","Position & size"),("L","W"),("Courbe","Curve"),("Angle","Corner"),("Entrée : valider · Échap : annuler","Enter to apply · Esc to cancel"),("Proportions verrouillées","Aspect ratio locked"),("Aperçu scène","Canvas preview"),("Molette : zoom   ·   Clic milieu : déplacer   ·   Ctrl + clic : sélection","Wheel: zoom   ·   Middle drag: pan   ·   Ctrl + click: select"),
 ("Modèle","Model"),("Disposition des touches","Key legends"),("Position des touches","Key positioning"),("Clavier","Keyboard"),("Périphérique sélectionné","Selected device"),("Forme","Shape"),("Taille","Size"),("Orientation","Orientation"),("Taille relative","Relative size"),("Réglages de la scène","Canvas settings"),("Appareil","Device"),
 ("Scène 2D","2D canvas"),("Retour au clavier","Back to keyboard"),("Touches","Keys"),("Ligne","Line"),("Matrice","Grid"),("Miroir","Mirror"),("Activer la scène","Enable canvas"),("Scène activée","Canvas enabled"),
 ("Hors ligne · position conservée","Offline · placement retained"),("Pont indisponible","Bridge unavailable"),("Mets à jour le pont pour utiliser la scène.","Update the bridge to use the canvas."),("Active une sortie pour commencer.","Enable an output to get started."),("Les périphériques actifs apparaissent ici automatiquement.","Active devices appear here automatically."),
 ("Source externe · scène en attente","External source · canvas on standby"),("Glisse un appareil pour le déplacer et son coin vert pour le redimensionner.","Drag a device to move it or its green corner to resize it."),("Aperçu uniquement · active la scène pour l’envoyer aux appareils.","Preview only · enable the canvas to send it to devices."),
 ("Pont v1 · 87 touches uniquement","Bridge v1 · 87 keys only"),("Aucun clavier compatible détecté","No compatible keyboard detected"),("Utiliser le modèle","Use detected model"),("Modèle manuel","Manual model"),("Zones uniquement","Zones only"),("Calibrer les LED","Calibrate LEDs"),("Source Studio requise","Studio source required"),
 ("Clique sur une touche puis vérifie la LED qui clignote pendant 5 s.","Click a key, then check which LED blinks for 5 seconds."),("Tester","Test"),("Confirmer","Confirm"),("Permuter","Swap"),("Réaffecter","Reassign"),("Déjà associée","Already assigned"),("Enregistrement local par appareil","Saved locally per device"),("Réassociation manuelle après reconnexion","Re-link manually after reconnecting"),
 ("Réassocier","Re-link"),("Réinitialiser les LED","Reset LED mapping"),("Confirmer le reset","Confirm reset"),("Calibration réinitialisée","Calibration reset"),("Effacer les associations de ce clavier ?","Clear mappings for this keyboard?"),("Calibration restaurée","Calibration restored"),("Association enregistrée","Mapping saved"),("Fermer","Close"),
 ("Hors ligne","Offline"),("En ligne","Online"),("Ancienne version","Older version"),("Rendu","Render"),("Envoi","Send"),("Pont","Bridge"),("Canal fermé","Channel closed"),("Source inactive","No source"),
 ("Périphérique","Device"),("État","State"),("Dernier envoi","Last write"),("Remplacées","Replaced"),("Erreurs","Errors"),("Reconnexions","Reconnects"),
 ("Aucune sortie ouverte depuis le démarrage.","No output opened this session."),("Mets à jour le pont pour afficher les mesures par périphérique.","Update the bridge for per-device metrics."),("Pont indisponible. Nouvelle tentative automatique…","Bridge unavailable. Retrying automatically…"),
 ("FPS sur 2 s   ·   p50 / p95 en ms   ·   délai par sortie : réception → écriture","FPS over 2 s   ·   p50 / p95 in ms   ·   output delay: receipt → write"),("Écritures","Writes"),("Désactivé","Disabled"),("En veille","Suspended"),("Canal ouvert","Channel open"),
 ("Tout télécharger","Download all"),("Téléchargement","Downloading"),("Annulation…","Cancelling…"),("Annulé","Cancelled"),("Terminé","Finished"),("échecs","failed"),
 ("Pixelblaze · API non prise en charge","Pixelblaze · Unsupported runtime"),("Adaptation non disponible","No local adaptation"),("Non compatible","Unsupported"),("Capture d’écran SignalRGB requise","Requires SignalRGB screen capture"),("Module externe manquant : /src/main.ts","Missing external module: /src/main.ts"),("API SignalRGB Vision requise","Requires SignalRGB Vision API"),("Télémétrie iRacing requise","Requires iRacing telemetry"),
 ("iRacing · Windows requis","iRacing · Windows required"),
 ("Dossier des plugins WASM","WASM plugin folder"),
 ("Dépôts GitHub","GitHub repositories"),("GitHub · Résultats partiels","GitHub · Partial results"),
 ("WASM · API non prise en charge","WASM · Unsupported API or dependency"),("WASM · module invalide","WASM · Missing or invalid module"),
 ("Accéléromètre Pixelblaze requis","Requires a Pixelblaze accelerometer"),
 ("Séquenceur audio Pixelblaze non pris en charge","Unsupported Pixelblaze audio sequencer"),
 ("Test de performances sans rendu LED","Performance test without LED output"),
 ("Copie entre segments WLED non disponible","WLED segment copying unavailable"),
 ("Sprite Akemi non intégré","Akemi sprite not included"),
 ("Analyse audio LedFx sans rendu LED","LedFx audio analysis without LED output"),
 ("Module natif requis","Native module required"),
 ("Choisir un fichier…","Choose a file…"),("Changer de fichier…","Change file…"),
 ("Sélectionnez une image ou un GIF dans les réglages de l’effet.","Choose an image or GIF in the effect settings."),
 ("Entrées / Jeux","Inputs / Games"),("Port indisponible","Port unavailable"),("■ Fixe","■ Solid"),("♫ Lightscript audio","♫ Audio Lightscript"),("◈ Lightscript visuel","◈ Visual Lightscript"),
 ("En attente de l’ESP","Waiting for ESP"),("Échec de l’installation ou du rendu","Install or render failed"),("Dégradé non pris en charge","Unsupported gradient"),("Téléchargement impossible","Download failed"),("Délai de rendu dépassé","Render timed out"),("Révision modifiée sur GitHub","Source revision changed"),("Moteur d’installation indisponible","Installer unavailable"),
 ("Couleur","Color"),("Couleur fixe","Solid color"),("Priorité : jeu actif, puis WLED UDP, puis effet sélectionné.","Priority: active game, then WLED UDP, then the selected effect."),("Pont USB déconnecté","USB bridge disconnected"),("Clique sur l’étoile d’un effet pour l’ajouter aux favoris.","Click the star on an effect to add it to your favorites."),
 ("Glisse une touche pour déplacer son point lumineux. Ctrl + clic pour grouper les touches.","Drag a key to move its light. Ctrl + click to group keys."),
 ("Grille de 5 px","5 px grid"),("Aligner en ligne","Align row"),("Aligner en colonne","Align column"),("Les positions sont enregistrées automatiquement.","Positions are saved automatically."),
 ("Un jeu prend la priorité sur l’effet du bureau jusqu’à sa fermeture.","Games take priority over the desktop effect until they close."),
 ("En direct","Live"),("En attente","Waiting"),("Éclairage du bureau","Desktop lighting"),("Effets Rust","Rust effects"),("Blanc fixe","Solid white"),
 ("Entrée DRGB : 127.0.0.1:21324 · 87 LED. Sans signal, reprise de l’effet sélectionné.","DRGB input: 127.0.0.1:21324 · 87 LEDs. Falls back to the selected effect."),
 ("Lightscripts lance le moteur HTML et l’audio uniquement à la demande.","Lightscripts starts the HTML renderer and audio only when needed."),
 ("Fermer la fenêtre garde l’éclairage actif. Double-clique sur l’icône de notification pour revenir.","Closing this window keeps lighting active. Double-click the tray icon to return."),
 ("Quitter RGB Nexus","Quit RGB Nexus"),("Échec de sauvegarde","Save failed"),("En attente de l’ESP","Waiting for ESP"),("Bureau   /   Blanc fixe","Desktop   /   Solid white"),("Bureau   /   Pause","Desktop   /   Paused"),
 ("Connexion au pont…","Connecting to bridge…"),("Ouvrir RGB Nexus","Open RGB Nexus"),("Effet suivant","Next effect"),
 ("‹  Sorties","‹  Outputs"),("Autonome","Autonomous"),("Appareil déconnecté","Device disconnected"),
 ("Réglages LampArray HID","LampArray HID settings"),("Réglages communs à tous les appareils LampArray HID.","Shared settings for all LampArray HID devices."),
 ("Fermez l’ancien RGB Bridge ou libérez le port local, puis relancez Studio.","Close the old RGB Bridge or free the local port, then restart Studio."),
 ("Mets à jour RGB Bridge pour changer de mode.","Update RGB Bridge to switch modes."),
 ("Le firmware gère l’éclairage. Studio et les jeux ne transmettent plus de couleurs à cet appareil.","Firmware controls the lights. Studio and games no longer send colors to this device."),
 ("Studio et les jeux pilotent cet appareil. Le mode autonome rend la main au firmware.","Studio and games control this device. Autonomous mode returns control to its firmware."),
 ("Raccourcis Fn / HID","Fn / HID shortcuts"),("Commandes Fn locales","Local Fn controls"),("Entrée Fn non détectée","Fn input not detected"),
 ("Raccourcis partagés entre les X51","Shortcuts shared across X51 keyboards"),("Entrée Fn connectée","Fn input connected"),
 ("Les raccourcis Studio agissent sur toutes les sorties. Ils ne modifient pas la mémoire du clavier.","Studio shortcuts control all outputs. They do not change keyboard memory."),
 ("Aucun raccourci spécifique à ce modèle.","No model-specific shortcuts."),("Disposition et calibration","Layout and calibration"),
 ("Repasse en mode Studio pour tester les LED.","Switch to Studio mode to test the LEDs."),
 ("L’identification et la calibration nécessitent Studio comme source active.","Identification and calibration require Studio as the active source."),
 ("Réinitialiser la lumière","Reset lighting"),
 ("Réglages du canevas","Canvas settings"),("En attente de RGB Bridge…","Waiting for RGB Bridge…"),
 ("Application : 60 Kio   ·   Bootloader : 4 Kio, exclu de l’écriture","Application: 60 KiB   ·   Bootloader: 4 KiB, never overwritten"),
 ("Échec d’écriture ou de vérification","Write or verification failed"),
 ("Ne débranche pas le clavier. La restauration réécrira la sauvegarde vérifiée.","Keep the keyboard connected. Recovery will write the verified backup."),
 ("Cette tentative utilise la même connexion USB. Arrêter peut laisser le clavier en mode ISP.","Recovery uses this same USB connection. Stopping may leave the keyboard in ISP mode."),
 ("Restaurer la sauvegarde vérifiée","Restore verified backup"),
 ("Ne débranche pas le clavier et ne ferme pas Studio.","Do not unplug the keyboard or close Studio."),
 ("Double lecture et sauvegarde locale","Two reads and a local backup"),
 ("Le clavier sera indisponible en mode ISP. Il faudra le rebrancher à la fin.","The keyboard will be unavailable in ISP mode. Reconnect it after the operation."),
 ("Après sauvegarde, l’application sera remplacée. Une coupure peut bloquer le clavier.","After backup, the keyboard firmware will be replaced. Losing power can disable the keyboard."),
 ("Sinowisp active la lecture via le bootloader, sans effacer l’application.","Sinowisp enables reading via the bootloader without erasing the application."),
 ("Débranche les autres claviers Sinowealth. Vérifie le modèle sur l’étiquette.","Disconnect other Sinowealth keyboards. Check the model on the label."),
 ("Tous les modèles","All models"),
 ("Sauvegarde seule","Backup only"),
 ("   ·   Firmware expérimental","   ·   Experimental firmware"),
 ("Programmateur","Programmer"),
 ("Disponibilité","Availability"),
 ("Version disponible","Available version"),
 ("Version sélectionnée","Selected version"),
 ("Tape un modèle ou un identifiant USB…","Type a model or USB ID…"),
 ("Vérifie le modèle : plusieurs claviers partagent le même ID USB.","Check the model: multiple keyboards share the same USB ID."),
 ("Révision USB incompatible","USB revision mismatch"),
 ("Interface de programmation absente","Programming interface not found"),
 ("Le firmware détecté appartient à un autre modèle","The installed firmware belongs to another model"),
 ("Image non reconnue pour ce modèle","Unrecognized image for this model"),
 ("Firmware installé non reconnu : sauvegardé sans écriture","Unknown firmware: backed up without writing"),
 ("Image invalide pour ce modèle","Invalid image for this model"),
 ("Sauvegarde locale","Local backup"),
 ("Aucune image disponible","No image available"),
 ("Empreinte de version incorrecte","Release fingerprint mismatch"),
 ("‹  Modèles","‹  Models"),
 ("Téléchargement et vérification de l’image Fensoft…","Downloading and verifying the Fensoft image…"),
 ("✓  Modèle confirmé","✓  Confirmed model"),
 ("Je confirme le modèle et la disposition","I confirm the model and layout"),
 ("Installer LampArray","Install LampArray"),
 ("Télécharger LampArray","Download LampArray"),
 ("Image OEM absente","No local OEM image"),
 ("Choisis une image .bin ou .hex de ce modèle. Les dumps complets sont refusés.","Select a .bin or .hex for this model. Full flash dumps are rejected."),
 ("Sinowisp connaît ce profil, mais Fensoft ne publie pas de firmware pour ce modèle.","Sinowisp supports this profile, but Fensoft does not publish firmware for this model."),
 ("La sauvegarde compare deux lectures avant de conserver une copie dans le dossier du modèle.","Backup compares two reads before saving a copy in this model’s folder."),
 ("Le modèle et la disposition doivent correspondre, même si les identifiants USB sont identiques.","The model and layout must match, even if the USB IDs are identical."),
 ("Sauvegarde vérifiée","Backup verified"),
 ("Écrire le firmware","Write firmware"),
 ("Démarrer la sauvegarde","Start backup"),
 ("Sauvegarder le firmware","Back up firmware"),
 ("Installer SMK + Fn HID","Install SMK + Fn HID"),
 ("Restaurer le firmware OEM","Restore OEM firmware"),
 ("Images locales vérifiées","Verified local images"),
 ("Ouvrir les sauvegardes","Open backups"),
 ("Version installée non publiée par le clavier","The keyboard does not report its firmware version"),
 ("La sauvegarde identifie la version par son empreinte et conserve une copie avant toute écriture.","Backup identifies the build by its fingerprint and saves a copy before any write."),
 ("Sauvegarde restaurée","Backup restored"),
 ("Firmware vérifié","Firmware verified"),
 ("Opération non terminée","Operation incomplete"),
 ("Écriture incomplète : une récupération matérielle peut être nécessaire.","Incomplete write: hardware recovery may be necessary."),
 ("Si le clavier est en mode ISP, débranche puis rebranche son câble USB.","If the keyboard is in ISP mode, unplug and reconnect its USB cable."),
 ("Libération du clavier","Releasing keyboard"),
 ("Une opération est déjà en cours","Another operation is in progress"),
 ("RGB Bridge indisponible ou trop ancien","RGB Bridge is unavailable or needs an update"),
 ("Clavier encore utilisé par RGB Bridge","RGB Bridge is still using the keyboard"),
 ("Image absente ou altérée","Missing or altered image"),
 ("Interface de transfert ISP absente","ISP transfer interface not found"),
 ("Conflit USB : débranche les autres claviers ISP","USB conflict: disconnect other ISP keyboards"),
 ("Descripteur HID invalide","Invalid HID descriptor"),
 ("Plusieurs claviers compatibles : n’en garde qu’un","Multiple compatible keyboards: connect only one"),
 ("Le clavier n’est pas passé en mode ISP","The keyboard did not enter ISP mode"),
 ("Les deux lectures de la mémoire diffèrent","The two flash reads do not match"),
 ("Bootloader non reconnu : écriture refusée","Unknown bootloader: write refused"),
 ("Effacement de l’application","Erasing application"),
 ("Écriture","Writing"),
 ("Vérification","Verifying"),
 ("Passage en mode ISP","Entering ISP mode"),
 ("Lecture 1 / 2","Reading 1 / 2"),
 ("Lecture 2 / 2","Reading 2 / 2"),
 ("Zone réservée non vide","Reserved area is not empty"),
 ("HEX invalide","Invalid HEX file"),
 ("HEX incomplet","Incomplete HEX file"),
 ("HEX invalide ou hors limites","Invalid or out-of-range HEX file"),
 ("Format attendu : .bin ou .hex","Expected .bin or .hex"),
 ("Fichier trop volumineux","File too large"),
 ("Sauvegarde locale endommagée","Damaged local backup"),
 ("Opération interrompue","Operation interrupted"),
 ("Arrêter","Stop"),
 ("RGB · Tout clavier","RGB · Any keyboard"),("Luminosité +","Brightness +"),("Luminosité −","Brightness −"),
 ("Vitesse −","Speed −"),("Vitesse +","Speed +"),("Couleur +","Color +"),("Couleur −","Color −"),
 ("Vers la gauche","Move left"),("Vers la droite","Move right"),("Éteindre","Lights off"),
 ("Rétablir cette touche","Reset this key"),("Appuie sur Fn + touche ou sélectionne un ID à gauche.","Press an Fn shortcut or select an ID on the left."),
 ("Rechercher un effet ou un dépôt","Search effects or repositories"),("Sans audio","No audio"),("Sélectionné","Selected"),("Test en cours…","Testing…"),("Réessayer","Retry"),
 ("Désinstaller","Uninstall"),("Sans paramètres","No parameters"),("Vérification et test hors ligne en cours…","Verifying and testing offline…"),("Installer vérifie le fichier et teste son rendu avant l’installation.","Install verifies the file and tests rendering before installation."),
 ("Recherche par nom ou code","Search by name or code"),("Aucun résultat","No results"),("Aucun résultat. Essaie un autre nom ou change de filtre.","No results. Try a different name or filter."),
 ("Changer","Change"),("Périphérique","Device"),("Trames envoyées","Frames sent"),("Erreurs USB","USB errors"),("Source active","Active source"),("Touches sélectionnées","Selected keys"),("Interface partielle","Partial interface"),("Anglais par défaut","English fallback"),("Interface complète","Full interface"),
 ("Aucune LED allumée lors du test","No LEDs lit during test"),("Capteurs SignalRGB indisponibles","SignalRGB sensors unavailable"),("API SignalRGB indisponible","SignalRGB API unavailable"),("licence non précisée","unspecified license"),
 ("résultats","results"),("dépôts GitHub","GitHub repositories"),("installés","installed"),("Éch","Esc"),("Maj","Shift"),("Verr","Caps"),("Espace","Space"),("Entrée","Enter"),("Retour","Backspace"),("Sup","Del"),("Début","Home"),("Fin","End"),("Imp","Prt"),("Déf","Scr"),
 ("Lightscripts en attente   ·   effet de secours","Waiting for Lightscripts   ·   fallback"),("WLED en attente   ·   effet de secours","Waiting for WLED   ·   fallback")
 ]);
 for group in tools() {
 let mut rows = group.iter().copied().flat_map(str::lines);
 let keys: Vec<_> = rows.next().unwrap().split('|').skip(1).collect();
 for row in rows {
     let mut fields = row.split('|');
     let pack = all.get_mut(fields.next().unwrap()).unwrap();
     pack.extend(keys.iter().copied().zip(fields));
 }
 }
 all
})
}
fn base(id: &str) -> &str {
    match id {
        "zh-TW" | "zh-HK" | "zh-MO" | "zh-Hant" => "zh-Hant",
        _ => id.split('-').next().unwrap_or(id),
    }
}
pub fn has_pack(id: &str) -> bool {
    base(id) == "fr" || packs().contains_key(base(id))
}
pub fn coverage(id: &str) -> &'static str {
    match base(id) {
        "fr" | "en" => tr("Interface complète"),
        _ if has_pack(id) => tr("Interface partielle"),
        _ => tr("Anglais par défaut"),
    }
}
thread_local! {static ACTIVE:RefCell<String>=RefCell::new("fr".into());}
pub fn use_language(id: &str) {
    ACTIVE.with(|a| *a.borrow_mut() = base(id).into());
}
pub fn tr(s: &str) -> &str {
    ACTIVE.with(|a| {
        let id = a.borrow();
        if id.as_str() == "fr" {
            return s;
        }
        let p = packs();
        p.get(id.as_str())
            .and_then(|d| d.get(s))
            .or_else(|| p["en"].get(s))
            .copied()
            .unwrap_or(s)
    })
}
#[test]
fn layout_strings_cover_every_locale() {
    for group in tools() {
        let mut rows = group.iter().copied().flat_map(str::lines);
        let keys: Vec<_> = rows.next().unwrap().split('|').skip(1).collect();
        let mut languages = std::collections::HashSet::new();
        for row in rows {
            let mut fields = row.split('|');
            let id = fields.next().unwrap();
            assert!(languages.insert(id));
            let values: Vec<_> = fields.collect();
            assert_eq!(values.len(), keys.len(), "{id}");
            for (key, value) in keys.iter().zip(values) {
                assert!(!value.trim().is_empty(), "{id}: {key}");
                assert_eq!(packs()[id][key], value);
            }
        }
        assert_eq!(languages.len(), packs().len());
    }
}

#[test]
fn check_packs() {
    for pack in packs().values() {
        assert!(pack.len() >= 24);
    }
    use_language("de-DE");
    assert_eq!(tr("Sortie"), "Ausgabe");
    use_language("aaa");
    assert_eq!(tr("Sortie"), "Output");
    use_language("fr");
}
