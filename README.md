# Despeje

Panel para ver qué apps ocupan espacio, cuáles no parece que uses y quitarlas sin romper el sistema. Para CachyOS, Arch y derivadas. Hecho en Rust con GTK4; no deja nada corriendo de fondo.

## Instalar

```
git clone https://github.com/christianestrada1102/despeje
cd despeje
./instalar.sh
```

La primera compilación tarda uno o dos minutos. Para actualizar: `git pull && ./instalar.sh`.

## Usar

Busca **Despeje** en tu lanzador. Marca las apps, dale a **Revisar y quitar** y verás todo lo que se va antes de confirmar.

- **Sugeridas:** más de 21 días sin actividad y nada de tu configuración las menciona.
- **Todas:** el resto de las que se pueden quitar.
- **Protegidas:** sistema, dependencias de otras apps y tus proyectos.

Atajos: `Ctrl+F` buscar, `Ctrl+R` volver a revisar.

## Antes de borrar

- El uso es una estimación por las fechas de los archivos de cada app. Linux no guarda cuándo abriste algo.
- Lee la lista completa del diálogo. Un script tuyo puede usar una librería sin que el sistema lo sepa.
- Las apps instaladas a mano y los datos van a la papelera. Los paquetes se quitan con `pacman -Rs` y se reinstalan con `sudo pacman -S nombre`.
- Para pedir la contraseña necesita un agente de polkit. Los escritorios completos ya lo traen; Omarchy también.

## Comandos

```
despeje lista [--sugeridas] [--json]
despeje ver ID
despeje recomendar ID "motivo"
despeje quitar ID... [--con-datos] [--confirmar]
```

Sin `--confirmar`, `quitar` sólo muestra el plan. Si usas Claude Code, pídele que revise tus apps con estos comandos: sus notas aparecen en el panel.

## Desinstalar

```
rm ~/.local/bin/despeje ~/.local/share/applications/dev.codebynas.Despeje.desktop ~/.local/share/icons/hicolor/scalable/apps/dev.codebynas.Despeje.svg
```

Iconos: [Radix Icons](https://github.com/radix-ui/icons), licencia MIT.
