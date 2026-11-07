# Bundled fonts

Latin subset, `woff2`, for the default pairing (Playfair Display for headings, Inter for body).

| File | Family | Weight |
|---|---|---|
| `playfair-700.woff2` | Playfair Display | 700 |
| `inter-400.woff2` | Inter | 400 |
| `inter-600.woff2` | Inter | 600 |

Both families are licensed under the SIL Open Font License 1.1, which allows bundling and redistribution. Keep the licence with the fonts if you ship them.

Source: the Fontsource packages, served by jsDelivr. To fetch another family or weight, use the same URL pattern (verified for these three files):

```
https://cdn.jsdelivr.net/fontsource/fonts/<family-slug>@latest/latin-<weight>-normal.woff2
```

For example `playfair-display@latest/latin-700-normal.woff2`. Download once and commit the file; never hotlink the CDN from the site.

How to load them in a Dioxus app: see "Fonts" in `references/type-and-color.md`.
