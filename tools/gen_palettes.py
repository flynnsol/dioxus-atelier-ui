#!/usr/bin/env python3
"""Generate crates/atelier-ui/assets/atelier-palettes.css from the Atelier plugin's palettes.md.

    python3 tools/gen_palettes.py ~/Projects/Dev-Projects/dioxus-atelier/skills/atelier-design/references/palettes.md

The plugin gives each palette's colour roles. This library adds one role, --color-accent-text: the accent as text
(large accent text, badges, the focus ring, the chosen option in a list), which needs 4.5:1 on the page, a surface,
the alternate surface and the soft accent badge's fill (16% accent over a surface). It is the accent itself when that
already passes, otherwise the accent with its OKLCH lightness moved (darker on light palettes, lighter on dark ones)
until it passes with a little margin. The plugin's muted text gets the same treatment on the page, a surface and the
alternate surface (a soft badge, an input group's addon), so it is the plugin's value wherever that already passes.
A soft accent badge straight on the page background is not covered: Emerald Lab's default accent text (kept equal to
atelier-tokens.css) is 4.26:1 there.
Emerald Lab keeps the values already in atelier-tokens.css, so the default and the palette agree (a test checks).

The rules the output must satisfy are tested in crates/atelier-ui/src/styles.rs.
"""
import re, sys
from pathlib import Path

MARGIN = 4.6
SOFT = 0.16  # the accent's share of the soft badge fill, as in .pill--soft.pill--accent in atelier-ui.css
EMERALD_TEXT = {"light": "#087a5c", "dark": "#2fe0b0"}  # as in atelier-tokens.css


def lin(c): return c / 12.92 if c <= 0.04045 else ((c + 0.055) / 1.055) ** 2.4
def unlin(c): return 12.92 * c if c <= 0.0031308 else 1.055 * c ** (1 / 2.4) - 0.055


def hex_to_rgb(h): h = h.lstrip("#"); return [int(h[i:i + 2], 16) / 255 for i in (0, 2, 4)]
def rgb_to_hex(rgb): return "#" + "".join(f"{round(max(0, min(1, c)) * 255):02x}" for c in rgb)


def to_oklab(rgb):
    r, g, b = [lin(c) for c in rgb]
    l = (0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b) ** (1 / 3)
    m = (0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b) ** (1 / 3)
    s = (0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b) ** (1 / 3)
    return (0.2104542553 * l + 0.7936177850 * m - 0.0040720468 * s,
            1.9779984951 * l - 2.4285922050 * m + 0.4505937099 * s,
            0.0259040371 * l + 0.7827717662 * m - 0.8086757660 * s)


def from_oklab(L, a, b):
    l = (L + 0.3963377774 * a + 0.2158037573 * b) ** 3
    m = (L - 0.1055613458 * a - 0.0638541728 * b) ** 3
    s = (L - 0.0894841775 * a - 1.2914855480 * b) ** 3
    r = 4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s
    g = -1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s
    bl = -0.0041960863 * l - 0.7034186147 * m + 1.7076147010 * s
    return [unlin(c) if c > 0 else 0 for c in (r, g, bl)]


def in_gamut(rgb): return all(-1e-4 <= c <= 1 + 1e-4 for c in rgb)


def with_lightness(rgb, L):
    """The colour with OKLCH lightness L, same hue; chroma is reduced only if it would leave the sRGB gamut."""
    _, a, b = to_oklab(rgb)
    for k in range(101):
        f = 1 - k / 100
        out = from_oklab(L, a * f, b * f)
        if in_gamut(out):
            return out
    return from_oklab(L, 0, 0)


def luminance(rgb):
    r, g, b = [lin(c) for c in rgb]
    return 0.2126 * r + 0.7152 * g + 0.0722 * b


def contrast(a, b):
    x, y = sorted([luminance(a), luminance(b)], reverse=True)
    return (x + 0.05) / (y + 0.05)


def soft_fill(v):
    """The soft accent badge's fill (.pill--soft.pill--accent: 16% accent, the rest transparent) over a surface."""
    accent, surface = hex_to_rgb(v["--color-accent"]), hex_to_rgb(v["--color-surface"])
    return [SOFT * a + (1 - SOFT) * s for a, s in zip(accent, surface)]


def readable(colour, grounds, mode, what):
    """`colour` if it already has MARGIN on every ground, otherwise `colour` with its OKLCH lightness moved (darker
    on light palettes, lighter on dark ones) until it does."""
    ok = lambda c: all(contrast(c, g) >= MARGIN for g in grounds)
    if ok(colour):
        return rgb_to_hex(colour)
    L = to_oklab(colour)[0]
    step = -0.005 if mode == "light" else 0.005
    for _ in range(200):
        L += step
        c = with_lightness(colour, L)
        if ok(c):
            return rgb_to_hex(c)
    raise SystemExit(f"no readable {what} for {rgb_to_hex(colour)} in {mode}")


def accent_text(v, mode):
    grounds = [hex_to_rgb(v[k]) for k in ("--color-bg", "--color-surface", "--color-surface-alt")] + [soft_fill(v)]
    return readable(hex_to_rgb(v["--color-accent"]), grounds, mode, "accent text")


def muted_text(v, mode):
    grounds = [hex_to_rgb(v[k]) for k in ("--color-bg", "--color-surface", "--color-surface-alt")]
    return readable(hex_to_rgb(v["--color-text-muted"]), grounds, mode, "muted text")


def parse(md):
    out = {}
    for name, body in re.findall(r"^## ([A-Z][A-Za-z ]+)\n(.*?)(?=^## |\Z)", md, re.S | re.M):
        blocks = re.findall(r"```css\n(.*?)```", body, re.S)
        if len(blocks) != 1 or "data-theme" not in blocks[0]:
            continue
        light, dark = blocks[0].split(':root[data-theme="dark"]')
        read = lambda t: dict(re.findall(r"(--color-[a-z-]+):\s*(#[0-9a-fA-F]{6});", t))
        out[name] = {"light": read(light), "dark": read(dark)}
    return out


ORDER = ["--color-bg", "--color-surface", "--color-surface-alt", "--color-text", "--color-text-muted", "--color-border",
         "--color-accent", "--color-accent-hover", "--color-accent-text", "--color-accent-contrast"]


def main(path):
    palettes = parse(Path(path).read_text())
    names = ["Olive Mist", "Ember Night", "Meadow Cream", "Emerald Lab", "Ink and Coral", "Ocean Glass", "Plum Dusk"]
    assert sorted(palettes) == sorted(names), sorted(palettes)
    css = ["@layer atelier.fonts, atelier.tokens, atelier.palettes, atelier.components;", "@layer atelier.palettes {",
           "/* The seven Atelier palettes, selected with data-palette on <html>. Generated by tools/gen_palettes.py from the",
           "   plugin's palettes.md (colour roles) plus --color-accent-text, which this library adds. Do not edit by hand.",
           "   Muted and accent text are darkened (light) or lightened (dark) where needed to keep 4.6:1 on the alternate",
           "   surface and, for accent text, on the soft accent badge's 16% fill over a surface.",
           "   The atelier.palettes layer comes after atelier.tokens, so a palette beats the default colours whatever order the",
           "   sheets load in; the light block excludes dark so it cannot win over its own dark block. Emerald Lab is the default. */", ""]
    for name in names:
        slug = name.lower().replace(" ", "-")
        for mode in ("light", "dark"):
            v = dict(palettes[name][mode])
            v["--color-text-muted"] = muted_text(v, mode)
            v["--color-accent-text"] = EMERALD_TEXT[mode] if name == "Emerald Lab" else accent_text(v, mode)
            sel = f':root[data-palette="{slug}"]' + ('[data-theme="dark"]' if mode == "dark" else ':not([data-theme="dark"])')
            css.append(f"/* {name}, {mode} */")
            css.append(sel + " {")
            css += [f"  {k}: {v[k]};" for k in ORDER]
            css += ["}", ""]
    # Every palette's accent at once, for a palette picker's swatches (PalettePicker): each option shows its own.
    for mode, sel in (("light", ":root"), ("dark", ':root[data-theme="dark"]')):
        css.append(f"/* Swatches, {mode}: each palette's accent, whichever palette is shown. */")
        css.append(sel + " {")
        css += [f"  --swatch-{n.lower().replace(' ', '-')}: {palettes[n][mode]['--color-accent']};" for n in names]
        css += ["}", ""]
    css[-1:] = ["}", ""]  # close the layer
    out = Path(__file__).resolve().parents[1] / "crates/atelier-ui/assets/atelier-palettes.css"
    out.write_text("\n".join(css))
    print(f"wrote {out}")


if __name__ == "__main__":
    main(sys.argv[1])
