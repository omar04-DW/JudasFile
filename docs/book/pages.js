// Written by tools/guide.py, from docs/guide/guide.html.
export const PAGES = [
  {
    "text": "JudasFile Guide d’utilisation Poser de faux fichiers parmi les vrais, et figer le programme qui y touche Version 1.0.0 Windows 10 et 11",
    "links": []
  },
  {
    "text": "À quoi sert JudasFile Un voleur de données et un ransomware font la même chose : ils ouvrent tes fichiers, un par un. JudasFile en ajoute quelques faux. Toi, tu ne les ouvres jamais. Si un programme le fait, il se trahit. Attirer Les leurres ont un nom tentant, comme « Mots de passe.xlsx ». Leur contenu est inventé. Reconnaître JudasFile retrouve le programme exact qui touche un leurre, en une quinzaine de millièmes de seconde. Figer Un programme suspect est mis en pause avant d’avoir lu le faux fichier. Il ne peut plus toucher les vrais. Expliquer Tu vois qui il est, ce qu’il a fait et pourquoi il est suspect. Ensuite, c’est toi qui décides. Ce qu’il ne fait pas JudasFile ne remplace ni ton antivirus, ni tes sauvegardes. C’est une alarme en plus : elle sonne quand un programme est déjà entré et commence à fouiller. S’il ne passe jamais par un leurre, elle ne sonne pas. Dans ce guide Comment le piège se referme 3 Installer et démarrer 4 Bien poser ses leurres 5 S’entraîner avec une fausse attaque 6 Le jour où ça mord 7 Lire une affaire 8 Prendre la bonne décision 9 Comprendre le score 10 En profiter au maximum 11 Questions et limites 12",
    "links": [
      {
        "to": 3,
        "label": "Comment le piège se referme",
        "box": [
          8.06,
          62.24,
          39.92,
          3.12
        ]
      },
      {
        "to": 4,
        "label": "Installer et démarrer",
        "box": [
          52.02,
          62.24,
          39.92,
          3.12
        ]
      },
      {
        "to": 5,
        "label": "Bien poser ses leurres",
        "box": [
          8.06,
          65.36,
          39.92,
          3.12
        ]
      },
      {
        "to": 6,
        "label": "S’entraîner avec une fausse attaque",
        "box": [
          52.02,
          65.36,
          39.92,
          3.12
        ]
      },
      {
        "to": 7,
        "label": "Le jour où ça mord",
        "box": [
          8.06,
          68.48,
          39.92,
          3.12
        ]
      },
      {
        "to": 8,
        "label": "Lire une affaire",
        "box": [
          52.02,
          68.48,
          39.92,
          3.12
        ]
      },
      {
        "to": 9,
        "label": "Prendre la bonne décision",
        "box": [
          8.06,
          71.59,
          39.92,
          3.12
        ]
      },
      {
        "to": 10,
        "label": "Comprendre le score",
        "box": [
          52.02,
          71.59,
          39.92,
          3.12
        ]
      },
      {
        "to": 11,
        "label": "En profiter au maximum",
        "box": [
          8.06,
          74.71,
          39.92,
          3.12
        ]
      },
      {
        "to": 12,
        "label": "Questions et limites",
        "box": [
          52.02,
          74.71,
          39.92,
          3.12
        ]
      }
    ]
  },
  {
    "text": "Comment le piège se referme Une baudroie attire ses proies avec une petite lumière. JudasFile fait pareil : la lumière, c’est le faux fichier. 1. Le leurre attend JudasFile demande à Windows de le prévenir avant que quelqu’un ouvre ce fichier. Il ne lit rien et n’utilise presque pas le processeur. 2. Un programme s’approche Il veut ouvrir le faux fichier. Windows le fait patienter et prévient JudasFile : pour l’instant, le programme n’a rien lu. 3. JudasFile cherche qui c’est Parmi tous les programmes ouverts, un seul est bloqué sur ce fichier. JudasFile le trouve et vérifie sa signature. 4. Il est figé S’il est suspect, il est mis en pause, avec les programmes qu’il a lancés. Il attend ta décision sans pouvoir bouger. Et mon antivirus ? Il ouvre aussi les leurres, comme tous les fichiers. JudasFile reconnaît les outils de Windows et les laisse passer. Il compte juste leur visite.",
    "links": []
  },
  {
    "text": "Installer et démarrer Un seul fichier, pas d’installation, pas de compte, et aucun droit d’administrateur. Télécharge le programme Sur la page du projet, ouvre « Releases » et prends judasfile.exe. Range-le dans un dossier où il restera, par exemple C:\\Outils. Lance-le Windows affiche sans doute un écran bleu : « Windows a protégé votre ordinateur ». C’est normal pour un petit projet gratuit, car une signature officielle coûte cher. Vérifie que le fichier vient bien de la page du projet, puis clique sur « Informations complémentaires » et « Exécuter quand même ». Pose tes premiers leurres Garde Documents et Bureau, puis clique sur « Poser 6 leurres ». C’est prêt. Fais-le démarrer avec Windows Dans les réglages, active « Démarrer avec Windows ». Un piège ne sert à rien s’il dort. Tu peux fermer la fenêtre : JudasFile continue, à côté de l’horloge. Un clic sur l’œil la rouvre. Un clic droit permet de mettre en pause ou de quitter. L’œil devient rouge quand un programme est figé.",
    "links": []
  },
  {
    "text": "Bien poser ses leurres Un bon leurre se trouve sur le chemin du voleur, mais pas sur le tien. Où ? Commence par Documents et Bureau, les premiers dossiers fouillés. Ajoute ensuite les dossiers qui comptent pour toi : photos, cours, travail. Combien ? Trois par dossier suffisent souvent. Certains noms passent en premier dans l’ordre alphabétique : c’est voulu, beaucoup de ransomwares suivent cet ordre. Cachés ou visibles ? Avec « Les cacher à mes yeux », tu ne les vois plus dans l’explorateur. Les programmes, eux, les voient presque toujours. Et si je les ouvre moi-même ? Rien de grave : JudasFile te montre le programme utilisé, et tu le laisses repartir. Dossier partagé dans le cloud Si ton dossier Documents est synchronisé, les leurres le sont aussi. Préviens les personnes avec qui tu le partages : ce sont de faux documents, sans aucune vraie donnée. Dans la liste, passe la souris sur un nom : le document correspondant s’avance dans la scène. La croix le retire. JudasFile n’efface que les fichiers qu’il a écrits lui-même.",
    "links": []
  },
  {
    "text": "S’entraîner avec une fausse attaque C’est la meilleure façon de comprendre. Un faux ransomware attaque pour de vrai, mais dans un dossier créé pour lui. Clique sur « Lancer une fausse attaque » JudasFile crée 40 fichiers sans valeur et 3 leurres. Un second programme arrive et veut tous les abîmer. Regarde le résultat Normalement, 0 fichier abîmé sur 40 : l’intrus touche un leurre d’abord, et il s’arrête là. Recommence sans protection Dans les réglages, coupe « Figer les programmes », puis relance l’attaque. Cette fois, les 40 fichiers y passent. N’oublie pas de réactiver le réglage après. Est-ce dangereux ? Non. L’intrus ne sait travailler que dans le dossier d’exercice, et seulement sur les fichiers de la liste créée pour lui. Il écrit du hasard dans des fichiers vides de sens. Le dossier est effacé à la fin.",
    "links": []
  },
  {
    "text": "Le jour où ça mord Une notification apparaît et la fenêtre s’ouvre. Pas de panique : le programme est figé, tu as tout ton temps. Ne redémarre pas l’ordinateur Le programme est en pause dans la mémoire. Si tu redémarres, il pourrait revenir libre. Ouvre l’affaire et lis son nom Le reconnais-tu ? Viens-tu de le lancer toi-même ? Si oui, c’est peut-être une fausse alerte. Regarde les preuves Une seule ouverture, c’est de la curiosité. Des fichiers rendus illisibles, c’est une attaque. Décide Dans le doute, arrête-le. Un programme honnête se relance, des fichiers chiffrés ne reviennent pas toujours. Si c’est une vraie attaque Arrête le programme, puis coupe le Wi-Fi ou débranche le câble réseau. Lance une analyse complète avec ton antivirus. Depuis un autre appareil, change tes mots de passe importants, en commençant par ta boîte mail. Garde le rapport : il aide la personne qui va t’assister. En France, le site cybermalveillance.gouv.fr explique quoi faire ensuite. Œil vert Tout est calme, les leurres sont à l’affût. Œil rouge Un programme est figé et attend ta décision. Figé Le programme est en pause. Il ne lit, n’écrit et n’envoie plus rien. Tu peux encore le relancer comme si rien ne s’était passé. Surveillé Un programme signé qui touche un ou deux leurres continue de tourner, mais tu es prévenu. Au troisième, ou dès qu’il en abîme un, il est figé.",
    "links": []
  },
  {
    "text": "Lire une affaire Chaque programme pris a son dossier. Tu le regardes à travers le judas, comme derrière une porte. Partie Ce qu’elle dit Le cadran Le danger, de 0 à 100. Il additionne les preuves, sans calcul caché. Les preuves Chaque point gagné, avec une phrase qui explique pourquoi. Ce qu’il a fait Le film des événements, à la seconde près. Qui est-il ? Son emplacement, sa commande et qui l’a lancé. « Lancé par » est souvent la ligne la plus utile : un script lancé par un document reçu par mail est très suspect. L’empreinte La suite SHA-256 identifie le fichier. Tu peux la chercher sur VirusTotal sans envoyer le programme. Les techniques Les numéros MITRE ATT&CK, le vocabulaire commun des équipes de sécurité. « Enregistrer le rapport » crée une page que tu peux imprimer ou envoyer à quelqu’un qui s’y connaît.",
    "links": []
  },
  {
    "text": "Prendre la bonne décision Trois choix, et aucun n’est pris à ta place. Ton choix Ce qui se passe Quand le prendre Arrêter ce programme Il est fermé, avec ceux qu’il a lancés. Les leurres abîmés sont refaits. Tu ne le connais pas, ou tu as un doute. Le laisser repartir Il reprend là où il en était. Tu l’as lancé toi-même et tu comprends pourquoi il a ouvert ce fichier. Lui faire confiance Il pourra toucher tes leurres sans être figé, tant que son fichier ne change pas. C’est un outil que tu utilises souvent, comme un logiciel de sauvegarde. Trois exemples facture_2291.exe, dans Téléchargements, sans signature Une vraie facture n’est pas un programme. Arrête-le, efface le fichier, puis lance ton antivirus. Ton logiciel de sauvegarde, signé par son éditeur C’est son travail d’ouvrir tous les fichiers. Vérifie son emplacement, puis fais-lui confiance. powershell.exe, lancé par Word PowerShell est honnête, mais il obéit à un script. Un document qui lance des commandes, c’est un piège classique. Arrête-le. Pourquoi je ne peux pas faire confiance à PowerShell ? Parce qu’il exécute n’importe quel script. Lui faire confiance une fois, ce serait ouvrir la porte à tous les scripts. JudasFile refuse donc, pour toi. Tu as changé d’avis ? Dans les réglages, la croix à côté d’un programme de confiance lui retire ce droit.",
    "links": []
  },
  {
    "text": "Comprendre le score Le score est une simple addition, limitée à 100. Tu peux la refaire à la main. 0 à 39, curieux Il a touché un leurre, sans rien faire de mal. 40 à 69, suspect Plusieurs signes sont réunis. À vérifier. 70 à 100, attaque Il fouille ou il détruit. Points Preuve Pourquoi +30 Un faux fichier ouvert Personne n’a de raison de le faire +15, +25 Deux leurres, puis trois ou plus Un hasard n’arrive pas plusieurs fois +10 Trop rapide pour un humain Deux leurres en moins de deux secondes +25 Contenu modifié Le document n’est plus celui que nous avions écrit +45 Contenu illisible Il ressemble à du hasard, comme un fichier chiffré. Remplace les 25 points +15 Fichier renommé Les ransomwares ajoutent leur extension +20 Fichier supprimé L’original disparaît après la copie chiffrée +20, +25 Sans signature, ou signature cassée Impossible de savoir qui l’a fait, ou il a été modifié +15 Lanceur de scripts Il obéit à un script, qui peut venir de n’importe où +10 Refuse de dire qui il est Windows ne nous laisse pas le regarder +10 Lancé d’un drôle d’endroit Dossier temporaire ou téléchargements Un score n’est pas une preuve de culpabilité Un petit outil honnête, sans signature, arrive vite à 50. Le score te dit où regarder, pas quoi penser.",
    "links": []
  },
  {
    "text": "En profiter au maximum Dix minutes au début, puis une minute par mois. Couvre les dossiers qui comptent Demande-toi : « Si je perdais ce dossier demain, est-ce que ça ferait mal ? » Si oui, ajoute trois leurres. Refais une fausse attaque chaque mois Comme un exercice incendie. Tu sauras tout de suite quoi faire le vrai jour. Garde une sauvegarde débranchée Un disque externe que tu ranges après usage. C’est la seule protection qui marche encore quand tout le reste a échoué. Vérifie de temps en temps le journal Chaque ligne dépend de la précédente. Si quelqu’un en change une, JudasFile le voit. Laisse peu de programmes de confiance Chacun est une exception. Retire ceux que tu n’utilises plus. Pour les curieux Dans un terminal, judasfile --journal vérifie le journal sans ouvrir la fenêtre, et judasfile --aide montre les autres commandes.",
    "links": []
  },
  {
    "text": "Questions et limites Mes données partent-elles quelque part ? Non. JudasFile ne se connecte jamais à Internet. Sa fenêtre parle seulement au programme, sur ton ordinateur. Est-ce que ça ralentit l’ordinateur ? Non. Il ne surveille pas le disque : c’est Windows qui le réveille quand un leurre est touché. Au repos, il prend environ 9 Mo de mémoire. Mon antivirus se méfie de JudasFile, est-ce normal ? C’est possible, car il met des programmes en pause et contient une fausse attaque. Ne coupe jamais ton antivirus pour lui : lis le code, ou construis-le toi-même. Comment le supprimer proprement ? Dans les réglages, coupe « Démarrer avec Windows » et clique sur « Retirer tous les leurres ». Quitte avec un clic droit sur l’œil, puis efface le programme et le dossier indiqué en bas des réglages. Ce qu’il faut savoir Un programme lancé en administrateur résiste Il a plus de droits que JudasFile, qui ne peut pas le figer. Tu es prévenu seulement s’il abîme un leurre. Un ransomware peut éviter les leurres S’il attaque d’abord un dossier sans leurre, des fichiers seront perdus avant l’alerte. D’où les sauvegardes. Il réagit, il n’empêche pas d’entrer Les mises à jour, la méfiance envers les pièces jointes et l’antivirus restent la première ligne. JudasFile doit être lancé S’il est arrêté ou en pause, les leurres sont de simples fichiers. Au redémarrage, il vérifie qu’aucun n’a changé. Une idée, un problème ? Le code est ouvert et gratuit, sous licence MIT. Tout se passe sur github.com/omar04-DW/JudasFile.",
    "links": [
      {
        "to": "https://github.com/omar04-DW/JudasFile",
        "label": "github.com/omar04-DW/JudasFile",
        "box": [
          60.74,
          74.89,
          26.67,
          1.69
        ]
      }
    ]
  }
];
