# PanchitoStudio

Estudio de música para Android, iOS y Windows, al estilo de FL Studio Mobile.

PanchitoStudio está basado en [Honeydew](https://github.com/daijro/honeydew) (commit `f2d8aa2`), que a su vez usa
código de [Lemon Studio](https://github.com/ItsAlphaNeon/Lemon-Studio). Licencia: [GPL-3.0-or-later](LICENSE).
El manual original está en [README.honeydew.md](README.honeydew.md). No tiene relación con Image-Line.

## Descargar

1. Abre la pestaña **Actions** del repositorio y entra en la última ejecución de **Build** que esté en verde.
2. Abajo, en **Artifacts**, descarga (necesitas iniciar sesión en GitHub):
   - `PanchitoStudio-android`: un APK para `armeabi-v7a` y `arm64-v8a` (Android 8 o superior).
   - `PanchitoStudio-ios`: IPA sin firmar; instálalo con AltStore, SideStore o Sideloadly (experimental).
   - `PanchitoStudio-windows-x64`: descomprime y abre `PanchitoStudio.exe`.

## Publicar en Releases

En **Actions → Build → Run workflow**, marca **Subir los archivos a Releases**. La etiqueta es opcional. Cuando terminan
las compilaciones, el APK, el IPA y el ZIP de Windows quedan en **Releases**.

## Cambios respecto a Honeydew

Al importar un `.flp`:

- El volumen, el paneo y el apagado de cada insert del mixer se aplican a sus canales.
- Los efectos apagados quedan apagados y conservan su nivel de mezcla.
- OTT se sustituye por el compresor multibanda (es una aproximación, no suena igual).
- Los marcadores de la playlist pasan a ser secciones.

## Slide notes

En el piano roll, las notas pueden marcarse como *slide* (deslizan el tono de las notas que están sonando, como en
FL Studio de PC). Las slide notes de un `.flp` se importan.

## Plugins VST

- **Windows:** VST2, VST3 y CLAP.
- **Android e iOS:** no se pueden ejecutar los VST de PC (VocalSynth 2, OTT, etc.). Son programas para procesadores
  x86 y Windows/macOS. Usa los efectos incluidos.

## Limitaciones

- El actualizador de la app aún no funciona: instala las versiones nuevas a mano.
- La carpeta de usuario y algunos textos internos todavía dicen "Honeydew".
- La biblioteca de sonidos no está en el repositorio; `tools/fetch-sounds.sh` la descarga al compilar.
