<div align="center">
  <h1>Despeje</h1>
  <p><strong>Panel para ver qué apps ocupan espacio en tu Linux, cuáles no parece que uses y quitarlas sin romper el sistema</strong></p>

  <p>
    <img src="https://img.shields.io/badge/Rust-000000?style=flat&logo=rust&logoColor=white" />
    <img src="https://img.shields.io/badge/GTK4-4A86CF?style=flat&logo=gtk&logoColor=white" />
    <img src="https://img.shields.io/badge/Arch_/_CachyOS-1793D1?style=flat&logo=archlinux&logoColor=white" />
    <img src="https://img.shields.io/badge/license-MIT-green?style=flat" />
  </p>

  <p>
    <a href="#instalación">📦 Instalar</a> ·
    <a href="https://github.com/christianestrada1102/despeje/issues">🐛 Reportar un problema</a>
  </p>
</div>

---

## ¿Qué es Despeje?

Una app nativa que junta en una sola lista los paquetes del sistema, las apps instaladas a mano y los accesos web. Estima cuáles llevan tiempo sin uso, protege lo que tu sistema necesita y te enseña el plan completo antes de quitar algo. No deja nada corriendo de fondo.

> Hecho y mantenido por **[Christian Estrada](https://github.com/christianestrada1102)** (@CodeByNas)
> Chihuahua, México

---

## Funcionalidades

| Función | Descripción |
|---|---|
| 🧹 Sugeridas | Apps con más de 21 días sin actividad que nada de tu configuración menciona |
| 🔒 Protegidas | Sistema, dependencias de otras apps y tus proyectos. No se pueden quitar desde aquí |
| 📋 Plan antes de borrar | Lista exacta de paquetes, librerías y archivos que se van, con su tamaño |
| 🗑️ Papelera | Las apps manuales y los datos van a la papelera, nunca se borran directo |
| 💾 Datos aparte | Sesiones, configuración y caché sólo se quitan si marcas la casilla |
| ⌨️ Terminal | Los mismos datos y acciones por comandos, con salida en JSON |
| 🤖 Notas de Claude | Claude Code puede revisar tus apps y dejar recomendaciones visibles en el panel |

---

## Vista previa

![Apps sugeridas con su detalle](docs/sugeridas.png)

![Plan completo antes de confirmar](docs/confirmar.png)

---

## Stack técnico

```
Rust                     → Inventario, reglas de seguridad y comandos
GTK4 + libadwaita        → Interfaz nativa
serde / serde_json       → Salida JSON e inventario guardado
pacman                   → Base de paquetes, simulación y desinstalación
polkit (pkexec)          → Ventana de contraseña del sistema
Radix Icons              → Iconos SVG (MIT)
```

---

## Estructura del proyecto

```
despeje/
├── src/
│   ├── main.rs               # Comandos de terminal y arranque del panel
│   ├── motor.rs              # Inventario, tamaños, señales de uso y clasificación
│   ├── quitar.rs             # Plan, barreras de seguridad y desinstalación
│   └── ui.rs                 # Ventana GTK4
├── data/
│   ├── estilo.css            # Colores y espaciado
│   ├── icons/                # Radix Icons y su licencia
│   └── dev.codebynas.*       # Icono y acceso del lanzador
├── docs/                     # Capturas
├── instalar.sh               # Compila e instala para tu usuario
└── README.md
```

---

## Cómo decide

Linux no guarda cuándo abriste cada app. El uso es una **estimación** con estas señales:

| Señal | De dónde sale |
|---|---|
| Actividad | Fecha más reciente en las carpetas de configuración, caché y datos de la app |
| Terminal | Historial de fish |
| Abierta ahora | Procesos en ejecución |
| Configuración | Menciones en Hyprland, Waybar, servicios de usuario y `~/.local/bin` |
| Predeterminada | Tipos de archivo y enlaces en `mimeapps.list` |

Si no encuentra rastros de uso, no la sugiere: la app podría guardar sus datos con otro nombre.

## Cómo quita

1. Vuelve a leer el sistema y se detiene si la app está abierta o protegida.
2. Simula la desinstalación con `pacman -Rs --print` y muestra todo lo que saldría.
3. Pide tu contraseña y quita los paquetes.
4. Manda a la papelera los archivos de apps manuales, y los datos si lo pediste.

Cada operación queda registrada en `~/.local/state/despeje/historial.jsonl`.

> **Lee la lista completa antes de confirmar.** Un script tuyo puede usar una librería sin que pacman lo sepa. Si no reconoces algo, déjalo.

---

## Instalación

### Requisitos

- CachyOS, Arch o una derivada con `pacman`
- Un agente de polkit para la contraseña (Omarchy, GNOME y Plasma ya lo traen)

### Pasos

```bash
# Clonar
git clone https://github.com/christianestrada1102/despeje.git
cd despeje

# Compilar e instalar (sin sudo; instala Rust y GTK4 si faltan)
./instalar.sh
```

La primera compilación tarda unos dos minutos. Después búscalo como **Despeje** en tu lanzador. Si tu cuenta tiene acceso al repo privado, clónalo con `gh repo clone christianestrada1102/despeje`.

Para actualizar: `git pull && ./instalar.sh`

### Desinstalar

```bash
rm ~/.local/bin/despeje \
   ~/.local/share/applications/dev.codebynas.Despeje.desktop \
   ~/.local/share/icons/hicolor/scalable/apps/dev.codebynas.Despeje.svg
```

---

## Comandos

| Comando | Descripción |
|---|---|
| `despeje` | Abre el panel |
| `despeje lista [--sugeridas] [--json]` | Lista las apps con su tamaño y clasificación |
| `despeje ver ID` | Detalle de una app |
| `despeje recomendar ID "motivo"` | Deja una nota visible en el panel |
| `despeje quitar ID... [--con-datos]` | Muestra el plan sin tocar nada |
| `despeje quitar ID... --confirmar` | Ejecuta el plan |

En el panel: `Ctrl+F` busca y `Ctrl+R` vuelve a revisar.

---

## Licencia

```
MIT License
Copyright (c) 2026 CodeByNas
```

El texto completo está en [LICENSE](LICENSE).

---

## Autor

**Christian Estrada**
Chihuahua, México

[![LinkedIn](https://img.shields.io/badge/LinkedIn-000000?style=for-the-badge&logo=linkedin&logoColor=white)](https://www.linkedin.com/in/christian-estrada-a59130386/)
[![GitHub](https://img.shields.io/badge/GitHub-100000?style=for-the-badge&logo=github&logoColor=white)](https://github.com/christianestrada1102)
[![X](https://img.shields.io/badge/X-000000?style=for-the-badge&logo=x&logoColor=white)](https://x.com/CodeByNas)

---

<div align="center">
  <p><sub>© 2026 CodeByNas · MIT License</sub></p>
</div>
