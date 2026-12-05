# fork: regenerates crates/ui-egui/src/icon_huge.rs and assets/icons/hugeicons/ (UPSTREAM.md > Hugeicons).
# Same approach as Magnus's Photo (highresno/photocraft scripts/fork/hugeicons.py). Hugeicons Free
# (stroke rounded, MIT) ships its icons as JS arrays, not SVG files. Usage:
#   npm pack @hugeicons/core-free-icons && tar xzf hugeicons-core-free-icons-*.tgz
#   HUGEICONS=package python3 scripts/fork/hugeicons.py
# Every SVG is written with the app's 1.75 stroke, so Hugeicons and the other icons match.
import os, re, shutil, sys
PKG = os.environ.get('HUGEICONS', 'node_modules/@hugeicons/core-free-icons')
REPO = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
STROKE = '1.75'
# App icon name -> Hugeicons name. None: no good match, the Tabler (or original) icon stays.
# Names not listed use the Hugeicons icon of the same name, or name-01, if one exists; VectorCraft's
# own `dc-*` glyphs change only when listed here. A trailing '*' fills the shape.
RENAME = {
    # Lucide names, picked as in Photo.
    'align-center-horizontal': 'align-vertical-center', 'align-center-vertical': 'align-horizontal-center',
    'flip-horizontal-2': 'flip-horizontal', 'flip-vertical-2': 'flip-vertical',
    'grid-3x3': 'grid-table', 'house': 'home-01', 'link-2-off': 'unlink-01', 'lock-open': 'square-unlock-02',
    'maximize-2': 'arrow-expand', 'move-diagonal-2': 'move-diagonal', 'pen-tool': 'pen-tool-03',
    'pen-tool-delete': 'pen-tool-minus', 'pipette': 'color-picker', 'redo-2': 'redo-01', 'undo-2': 'undo-03',
    'rotate-3d': 'rotate-three-d', 'rotate-cw': 'redo', 'rotate-ccw': 'undo', 'share-2': 'share-08',
    'spline-pointer': 'ease-curve-control-points', 'squares-exclude': 'pathfinder-exclude',
    'squares-intersect': 'pathfinder-intersect', 'squares-subtract': 'pathfinder-minus-front',
    'squares-unite': 'pathfinder-unite', 'squircle': 'square', 'text-cursor-input': 'input-cursor-text',
    'tornado': 'tornado-01', 'trash-2': 'delete-02', 'x': 'cancel-01', 'ellipsis': 'more-horizontal',
    'graduation-cap': 'mortarboard-01', 'message-circle': 'bubble-chat', 'type': 'text',
    'combine': None,
    # VectorCraft's own glyphs where Hugeicons has the same tool or command.
    'dc-selection': 'cursor-01', 'dc-direct': 'cursor-02', 'dc-group-select': 'cursor-add-selection-01',
    'dc-lasso': 'lasso-tool-01', 'dc-lasso-polygonal': 'lasso-tool-02', 'dc-lasso-enclosing': 'lasso-select',
    'dc-anchor': 'anchor-point', 'dc-reshape': 'node-edit',
    'dc-type': 'text', 'dc-type-area': 'text-square', 'dc-type-path': 'text-circle',
    'dc-spiral': 'spirals', 'dc-rect-grid': 'grid-table',
    'dc-rounded-rect': 'square', 'dc-ellipse': 'circle', 'dc-polygon': 'polygon',
    'dc-flare': 'sun-03', 'dc-knife': 'knife-01', 'dc-path-eraser': 'eraser-01',
    'dc-rotate': 'rotate-01', 'dc-scale': 'scale', 'dc-shear': 'skew',
    'dc-symbol-sprayer': 'spray-can', 'dc-live-bucket': 'paint-bucket', 'dc-live-select': 'cursor-magic-selection-01',
    'dc-shape-builder': 'shape-collection', 'dc-perspective': 'perspective', 'dc-blend': 'blend',
    'dc-graph-column': 'chart-column', 'dc-graph-bar': 'bar-chart-horizontal', 'dc-graph-line': 'chart-line',
    'dc-graph-area': 'chart-area', 'dc-graph-pie': 'pie-chart', 'dc-graph-radar': 'chart-radar',
    'dc-graph-scatter': 'chart-scatter', 'dc-graph-stacked-column': 'chart-column-stacked',
    'dc-graph-stacked-bar': 'chart-bar-stacked',
    'dc-artboard': 'artboard-tool', 'dc-artboards': 'artboard', 'dc-slice': 'slice',
    'dc-measure': 'ruler', 'dc-dimension': 'ruler-dimension-line',
    'dc-pathfinder': 'pathfinder-unite',
    'dc-pf-crop': 'pathfinder-crop', 'dc-pf-divide': 'pathfinder-divide', 'dc-pf-exclude': 'pathfinder-exclude',
    'dc-pf-intersect': 'pathfinder-intersect', 'dc-pf-merge': 'pathfinder-merge', 'dc-pf-minus-back': 'pathfinder-minus-back',
    'dc-pf-minus-front': 'pathfinder-minus-front', 'dc-pf-outline': 'pathfinder-outline', 'dc-pf-trim': 'pathfinder-trim',
    'dc-pf-unite': 'pathfinder-unite',
    'dc-al-left': 'align-left', 'dc-al-right': 'align-right', 'dc-al-top': 'align-top', 'dc-al-bottom': 'align-bottom',
    'dc-al-hcenter': 'align-horizontal-center', 'dc-al-vcenter': 'align-vertical-center',
    'dc-dist-left': 'distribute-horizontal-left', 'dc-dist-hcenter': 'distribute-horizontal-center',
    'dc-dist-right': 'distribute-horizontal-right', 'dc-dist-top': 'distribute-vertical-top',
    'dc-dist-vcenter': 'distribute-vertical-center', 'dc-dist-bottom': 'distribute-vertical-bottom',
    'dc-dist-hspace': 'align-horizontal-space-between', 'dc-dist-vspace': 'align-vertical-space-between',
    'dc-alignto-selection': 'align-selection', 'dc-alignto-key': 'align-key-object', 'dc-alignto-artboard': 'artboard',
    'dc-para-left': 'text-align-left', 'dc-para-center': 'text-align-center', 'dc-para-right': 'text-align-right',
    'dc-para-justify-left': 'text-align-justify-left', 'dc-para-justify-center': 'text-align-justify-center',
    'dc-para-justify-right': 'text-align-justify-right',
    'dc-folder': 'folder-01', 'dc-filter': 'filter', 'dc-help': 'help-circle', 'dc-transparency': 'transparency',
    'dc-grid-view': 'grid-view', 'dc-list-view': 'list-view',
    'dc-arrow-up': 'arrow-up-02', 'dc-arrow-down': 'arrow-down-02', 'dc-arrow-left': 'arrow-left-02',
    'dc-arrow-right': 'arrow-right-02', 'dc-new-item': 'add-square',
}
# Extra app icons for tools whose upstream icon is a framework catalog icon (the catalog is drawn
# first, so those names can't be replaced): `icons::tool_icon` points the tool at the `hr-` name.
EXTRA = {
    'hr-star': 'star', 'hr-pencil': 'pencil', 'hr-eraser': 'eraser', 'hr-scissors': 'scissor-01',
    'hr-eyedropper': 'color-picker', 'hr-hand': 'hand', 'hr-zoom': 'zoom-in', 'hr-wand': 'magic-wand-01',
    'hr-curvature': 'ease-curve-control-points', 'hr-reflect': 'flip-horizontal',
    'hr-panel-left': 'panel-left', 'hr-panel-right': 'panel-right',  # the Tools header's side toggle
}
# Fills drawn under an icon (the Selection arrow black, Direct Selection white, as users know them):
# the Hugeicons shape filled, written as `<name>-fill.svg`.
FILLED = {'dc-selection': 'cursor-01', 'dc-direct': 'cursor-02'}

def kebab(js_name):
    n = js_name[:-len('Icon')]
    return re.sub(r'(?<=[a-z])(?=[A-Z0-9])|(?<=[0-9])(?=[A-Z])|(?<=[A-Z])(?=[A-Z][a-z])', '-', n).lower()

def library():
    esm = os.path.join(PKG, 'dist', 'esm')
    return {kebab(f[:-3]): os.path.join(esm, f) for f in os.listdir(esm) if f.endswith('Icon.js')}

def svg(js_path, filled, fill_only=False):
    text = open(js_path, encoding='utf-8').read()
    body = ''
    for tag, attrs in re.findall(r'\["(\w+)", \{(.*?)\}\]', text):
        out = []
        for k, v in re.findall(r'(\w+): "([^"]*)"', attrs):
            if k == 'key': continue
            k = re.sub(r'[A-Z]', lambda m: '-' + m.group(0).lower(), k)
            if k == 'stroke-width': v = STROKE
            out.append(f'{k}="{v}"')
        body += f'<{tag} {" ".join(out)}/>'
    if not body: sys.exit(f'no shapes in {js_path}')
    fill = 'currentColor' if filled else 'none'
    if fill_only:
        body = re.sub(r'stroke="[^"]*"', 'stroke="none"', body)
        return f'<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="currentColor">{body}</svg>\n'
    return f'<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="{fill}">{body}</svg>\n'

lib = library()
data = open(f'{REPO}/crates/ui-egui/src/icon_tabler.rs').read()
base = re.findall(r'\("([^"]+)", include_bytes!\("\.\./\.\./\.\./assets/icons/([^"]+)"\)\)', data)
out = os.path.join(REPO, 'assets/icons/hugeicons')
if os.path.isdir(out): shutil.rmtree(out)
os.makedirs(out)
def write(h):
    filled = h.endswith('*'); h = h.rstrip('*')
    if h not in lib: sys.exit(f'missing hugeicon {h}')
    fn = h + ('-filled' if filled else '') + '.svg'
    with open(os.path.join(out, fn), 'w') as f: f.write(svg(lib[h], filled))
    return 'hugeicons/' + fn
rows, swapped = [], 0
for n, fallback in base:
    if n in RENAME: h = RENAME[n]
    elif n.startswith('dc-'): h = None
    else: h = n if n in lib else (n + '-01' if n + '-01' in lib else None)
    if h is None:
        rows.append((n, fallback)); continue
    rows.append((n, write(h))); swapped += 1
for n, h in EXTRA.items():
    rows.append((n, write(h)))
fills = []
for n, h in FILLED.items():
    fn = h + '-fill.svg'
    with open(os.path.join(out, fn), 'w') as f: f.write(svg(lib[h], False, fill_only=True))
    fills.append((n, 'hugeicons/' + fn))
shutil.copy(os.path.join(PKG, 'LICENSE.md'), os.path.join(out, 'LICENSE-hugeicons.txt'))
with open(f'{REPO}/crates/ui-egui/src/icon_huge.rs', 'w') as f:
    f.write('//! fork: Hugeicons Free (stroke rounded, MIT, <https://hugeicons.com>) drawn in place of the\n')
    f.write('//! Tabler, Lucide and VectorCraft icons (UPSTREAM.md › Hugeicons), like in Photo. Call sites keep\n')
    f.write("//! upstream's names; an icon with no good Hugeicons match keeps its Tabler or original SVG\n")
    f.write('//! (`icon_tabler::ICONS`). Generated by `scripts/fork/hugeicons.py`; rerun it after an upstream sync.\n\n')
    f.write('pub static ICONS: &[(&str, &[u8])] = &[\n')
    for n, fn in rows:
        f.write(f'    ("{n}", include_bytes!("../../../assets/icons/{fn}")),\n')
    f.write('];\n\n/// The Selection arrows\' fills, drawn under the outline (`icons::FILLS`).\n')
    for n, fn in fills:
        const = n.upper().replace('-', '_') + '_FILL'
        f.write(f'pub static {const}: &[u8] = include_bytes!("../../../assets/icons/{fn}");\n')
print(swapped, 'of', len(base), 'icons are Hugeicons, plus', len(EXTRA), 'tool icons')
