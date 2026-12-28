# Sicherheit

## Schwachstelle melden

Bitte **nicht** als öffentliches Issue. Nutze stattdessen auf GitHub unter
[Security → Report a vulnerability](https://github.com/Niklas970/Tast2ControllerRust/security/advisories/new)
die private Meldung.

*Please report vulnerabilities privately through GitHub's "Report a vulnerability" form, not as a public issue.*

## Unterstützte Versionen

Nur die neueste Version aus den [Releases](https://github.com/Niklas970/Tast2ControllerRust/releases/latest) bekommt Korrekturen.

## Gut zu wissen

- Updates lädt die App nur von GitHub Releases und prüft vor der Installation die SHA-256. Die EXE ist nicht signiert, deshalb warnt SmartScreen.
- Die Schlüssel aus dem Koppeln stehen unverschlüsselt in der lokalen Config. Gib die Datei nicht weiter.
