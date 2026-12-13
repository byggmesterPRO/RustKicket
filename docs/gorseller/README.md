# RustKicket — README showcase images

Five 4K (3840 × 2160) promotional images, each in a **dark** and a **light** variant, built from HTML/CSS in
[`kaynak/`](kaynak/) using the app's own palette (`app/src/ui/tema.rs`) and font (Inter, `app/assets/fonts`).

| # | File | Concept | Message |
|---|---|---|---|
| 1 | `vitrin-koyu.png` / `vitrin-acik.png` | **Hero / showcase** | Name, tagline, key promises, illustrative app window |
| 2 | `ozellikler-*.png` | **Features grid** | 8 feature areas, tagged *No account* vs *Optional sign-in* |
| 3 | `hesap-*.png` | **Account options** | Guest (default) → Kick account → own developer app, plus the sign-in flow |
| 4 | `gizlilik-*.png` | **Privacy & security** | Connects to Kick only, zero telemetry, secrets in Credential Manager, the privacy test run |
| 5 | `temalar-*.png` | **Themes & languages** | AMOLED Black / Dark / Light, 70–130 % scale, six languages |

All channel names, chat lines and stream art are fictional. Kick's logo and branding are intentionally not used;
the hero carries the line *"Independent open-source project, not affiliated with Kick."*

## Regenerate

Edit the HTML in `kaynak/`, then:

```powershell
.\araclar\gorselleri-uret.ps1            # all images, 4K
.\araclar\gorselleri-uret.ps1 -Olcek 1   # quick 1920×1080 preview
```

Uses Microsoft Edge or Google Chrome in headless mode; no internet needed. Open any page directly in a browser
(add `?tema=acik` for the light variant) to tweak it live. If a font fails to load, a red banner appears on the image.

## Use in the README

GitHub picks the variant that matches the reader's theme:

```html
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/gorseller/vitrin-koyu.png">
  <source media="(prefers-color-scheme: light)" srcset="docs/gorseller/vitrin-acik.png">
  <img alt="RustKicket — a lightweight, fast and privacy-respecting desktop client for Kick" src="docs/gorseller/vitrin-koyu.png" width="100%">
</picture>
```

Current placement in `README.md` and `README.tr.md`: hero under the title, features at the start of *Features*,
themes after the features table, account options under *Account options*, privacy under *Privacy & security*.

---

## Design system

| Token | Dark | Light |
|---|---|---|
| Background | `#0B0D0F` | `#F3F4F6` |
| Card | `#15181C`, border `#252A30` | `#FFFFFF`, border `#DADDE2` |
| Text / muted | `#EEF0F2` / `#8B939C` | `#14171A` / `#5C6470` |
| Accent (green) | `#53FC18` | `#1FA80A` (text `#177D08`, AA contrast) |
| Optional / warning (amber) | `#E8B33A` | `#9A6200` |
| Live red | `#EB0400` | `#EB0400` |

- **Type:** Inter Bold for headlines (−2.5 % tracking), Inter Regular for body; uppercase eyebrow labels with 0.12 em tracking.
- **Layout:** 1920 × 1080 canvas rendered at 2×, 112 px side margins, 22 px card radius, faint 48 px grid with a soft green glow.
- **Iconography:** 2 px single-stroke line icons in tinted rounded squares.
- **Logo:** green rounded square with a black bold "R" (same as `app/assets/simge.png`).

## AI image-generation prompts

Use these to create alternative or decorative versions with an image model (Midjourney, DALL·E, Imagen,
Stable Diffusion, Firefly…). Image models often misspell text: generate **without text**, then add headlines in a
design tool, or reuse the HTML sources here for the text layer.

**Common negative prompt:** `text, letters, watermark, logo, Kick logo, real brand logos, real people, faces, streamer photos, blurry, low resolution, cluttered, distorted UI, extra fingers, jpeg artifacts`

### 1 · Hero / showcase

> Ultra-detailed 4K software product hero banner, 16:9. A sleek dark-mode Windows desktop streaming app window floating at a slight 3D angle on the right, soft drop shadow, left sidebar with circular gradient channel avatars, a large video player showing an abstract synthwave sunset over a neon green grid, a chat column with colorful usernames. Background near-black #0B0D0F with a faint square grid and a soft neon-green (#53FC18) glow. Empty negative space on the left for a headline. Minimal, premium, clean, Apple-keynote and Linear-style product marketing, crisp edges, high dynamic range. --ar 16:9

*Light variant:* replace "dark-mode" with "light-mode, white panels", background with "soft off-white #F3F4F6", glow with "subtle green #1FA80A tint".

### 2 · Features grid

> Clean 4K feature-overview graphic for a desktop app, 16:9, dark theme. A neat 4×2 grid of rounded cards (#15181C, thin #252A30 borders), each with a single-stroke line icon in a tinted green rounded square: grid of tiles, play button on a screen, chat bubble, star, paper plane, heart, half-filled circle, globe. Two of the cards have a warm amber accent instead of green. Generous spacing, soft green glow at the top, subtle grid background, documentation-quality, flat modern UI illustration, no text. --ar 16:9

### 3 · Optional account / guest mode

> 4K infographic for a software README, 16:9, dark mode. Three tall rounded cards in a row connected by small arrows, the first card highlighted with a glowing neon-green outline (the default "guest" option), the second with an amber accent (optional account), the third neutral grey (advanced developer option). Below, a horizontal four-step flow strip with icons: user, padlock, closing window, key. Calm, trustworthy, minimal, precise alignment, Inter-style geometric UI, no text. --ar 16:9

### 4 · Privacy & security

> Premium 4K privacy and security illustration for an open-source app, 16:9, dark background #0B0D0F. On the left, a network diagram: a bright green rounded-square app icon in the center with one solid neon-green line to a server node on the right, and four dashed faded red lines to crossed-out nodes for analytics, ads, bug reports and trackers on the left. Below it, a black terminal window with monospace lines and green "ok" results. On the right, a 2×3 grid of cards with line icons: crossed-out eye, server, padlock, key, shield with check mark, code brackets. Trustworthy, technical, minimal, crisp vector look, no readable text. --ar 16:9

### 5 · Themes & languages

> 4K product graphic, 16:9: three identical streaming-app windows side by side in pure black AMOLED, dark grey and light white themes, each showing a sidebar, synthwave video player and chat. Below, a wide card with six pill-shaped language chips and a second card with a green slider for interface size. Neon green accent #53FC18, soft glow, clean grid background, consistent spacing, modern SaaS marketing style, no text. --ar 16:9

### Optional extras

- **Social preview (1280 × 640, GitHub "Social preview"):** *Wide banner, dark #0B0D0F background with faint grid and green glow, a green rounded-square app icon with a bold black letter R on the left third, generous empty space for a title, a small tilted dark app window on the right, minimal, no other text. --ar 2:1*
- **Section divider (3840 × 400):** *Thin abstract banner, near-black background, a soft neon-green light streak and faint perspective grid fading to the edges, minimal, no text. --ar 48:5*
