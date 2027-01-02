"""rails.py PACK: writes NAME.rails.json beside each gun and each part that has to do with rails.

Run it after any other script here that changed a model. What it writes is read off the voxels:
- `rails`: rows of teeth, 2 voxels of tooth and 2 of slot, which is 10 mm. On which `piece` and `side`, where the
  first one begins (`from`, along the piece), and how many `slots` there are.
- `reach`: how far a part goes behind and ahead of the point that it is put on with, in voxels: what clamps it, and
  all of it.

It also writes NAME.slots.json, for what has no teeth itself but slots for short rails (ar15/slots.py), and for those rails:
- `slots`: rows of them. Of which `kind`, on which `piece` and `side`, where the rearmost one begins (`from`, along the piece),
  and how `many` there are, `every` so many voxels. `surface` is how far out the side is there, and `middle` the line of the
  row on it, both in the cells of the piece: x and z for the sides, z and x for below.
- `takes`: how many in a row a short rail covers, and of which kind. Its point is where the first one begins.
"""
import glob, json, os, struct, sys
import numpy as np

SIDES = {'top': (2, 1), 'below': (2, -1), 'right': (0, 1), 'left': (0, -1)}
PLACES = {'sight': 'top', 'canted': 'top', 'magnifier': 'top', 'left': 'left', 'right': 'right', 'under': 'below'}
MOVES = {'magazine', 'round', 'trigger', 'grip', 'stock', 'selector', 'bolt', 'charging_handle'}
TOOTH, EVERY, FEWEST, DEEP = 2, 4, 4, 8
APART = 40
KINDS = {'em_lock': (13, 16), 'keymood': (6, 8)}
# How many slots each of the short rails covers.
TAKES = {'em_lock_short_rail': 2, 'em_lock_long_rail': 3, 'keymood_short_rail': 3, 'keymood_long_rail': 5}


def models(path):
    data = open(path, 'rb').read()
    at, found = data.index(b'MAIN') + 12, []
    while at < len(data):
        name, (size, _) = data[at:at + 4], struct.unpack('<II', data[at + 4:at + 12])
        if name == b'XYZI':
            found.append(np.frombuffer(data[at + 16:at + 12 + size], np.uint8).reshape(-1, 4)[:, :3].astype(int))
        at += 12 + size
    return found


def rows(voxels, side):
    """(from, slots) of each row of teeth on the outer layers of one side."""
    axis, sign = SIDES[side]
    out, found = voxels[:, axis] * sign, []
    for deep in range(DEEP):
        filled = set(voxels[out == out.max() - deep][:, 1].tolist())
        for start in sorted(filled):
            if start - 1 in filled:
                continue
            count = 0
            while all(start + EVERY * count + i in filled for i in range(TOOTH)) \
                    and not any(start + EVERY * count + i in filled for i in range(TOOTH, EVERY)):
                count += 1
            ends = start + EVERY * count
            if count >= FEWEST and not any(start < a + EVERY * n and a < ends for a, n in found):
                found.append((start, count))
    return sorted(found)


def reach(voxels, point, side):
    """How far it goes behind and ahead of its point: what is at the rail, and all of it."""
    axis, sign = SIDES[side]
    off = (voxels[:, axis] - point[axis]) * sign
    along = lambda some: [int(round(point[1] - some.min())), int(round(some.max() + 1 - point[1]))]
    near = voxels[(off > -1.5) & (off < 3.5)][:, 1]
    whole = along(voxels[:, 1])
    return {'clamp': along(near) if len(near) else whole, 'whole': whole}


def is_clamped(voxels, point, side):
    axis, sign = SIDES[side]
    off = (voxels[:, axis] - point[axis]) * sign
    near = np.unique(voxels[(off > -1.5) & (off < 3.5)][:, 1])
    return len(near) < 2 or np.diff(near).max() < APART


def runs(line):
    """(from, long) of each gap in a row of cells."""
    gaps = np.flatnonzero(np.diff(np.r_[1, line, 1]))
    return [(int(a), int(b - a)) for a, b in zip(gaps[::2], gaps[1::2])]


def slots(voxels, points):
    """The rows of slots on the surfaces where a part can go, with a middle line through its point."""
    cells = np.zeros(voxels.max(0) + 1, bool)
    cells[tuple(voxels.T)] = True
    found = []
    for side in ('left', 'right', 'below'):
        axis, sign = SIDES[side]
        at = points.get('under' if side == 'below' else side)
        if at is None and side == 'right' and 'left' in points:
            # The same as on the left, on the other side of the middle, which is that of the rail on top.
            top = voxels[voxels[:, 2] == voxels[:, 2].max()][:, 0]
            at = [int(top.min() + top.max() + 1 - points['left'][0]), *points['left'][1:]]
        if at is None:
            continue
        surface, middle = int(at[axis]), int(at[2 - axis])
        lines = (cells if axis == 0 else cells.transpose(2, 1, 0))[:, :, middle]
        layer = lines[max(surface, 0):surface + 2] if sign < 0 else lines[max(surface - 2, 0):max(surface, 0)]
        layer = layer.any(0) if len(layer) else np.zeros(0, bool)
        for kind, (long, every) in KINDS.items():
            those = [a for a, n in runs(layer) if n == long]
            if len(those) > 1 and set(np.diff(those)) == {every}:
                found.append({'kind': kind, 'piece': None, 'side': side, 'from': those[0], 'many': len(those), 'every': every,
                              'surface': surface, 'middle': middle})
    return found


def write_slots(path, rows, takes):
    if not rows and not takes:
        if os.path.exists(path):
            os.remove(path)
        return
    text = ['{']
    if rows:
        text += ['  "slots": [', ',\n'.join('    ' + json.dumps(row) for row in rows), '  ]' + (',' if takes else '')]
    if takes:
        text += ['  "takes": ' + json.dumps(takes)]
    open(path, 'w', newline='\n').write('\n'.join(text + ['}']) + '\n')


def write(path, rails, reaches):
    if not rails and not reaches:
        if os.path.exists(path):
            os.remove(path)
        return False
    line = lambda what: json.dumps(what)
    text = ['{']
    if rails:
        text += ['  "rails": [', ',\n'.join('    ' + line(rail) for rail in rails), '  ]' + (',' if reaches else '')]
    if reaches:
        text += ['  "reach": {', ',\n'.join(f'    "{at}": {line(one)}' for at, one in reaches.items()), '  }']
    open(path, 'w', newline='\n').write('\n'.join(text + ['}']) + '\n')
    return True


def main(pack):
    written = 0
    folders = glob.glob(f'{pack}/weapons/*/') + glob.glob(f'{pack}/items/*/')
    # Short rails have a model for each side that they can be on.
    folders += [f'{pack}/items/{name}/{side}/' for name in TAKES for side in ('left', 'right')]
    for folder in sorted(folders):
        name = os.path.basename(folder.rstrip('/'))
        base, rails, reaches, holes = f'{folder}{name}', [], {}, []
        sheet = f'{folder}item.json'
        if os.path.exists(sheet) and 'attachment' not in json.load(open(sheet)).get('tags', []):
            continue
        if not os.path.exists(f'{base}.vox'):
            continue
        all_models = models(f'{base}.vox')
        if os.path.exists(f'{base}.rig.json'):
            parts = json.load(open(f'{base}.rig.json'))['parts']
            pieces = [(p['name'], all_models[int(p['model'].split('#')[1])], p.get('points', {})) for p in parts]
        else:
            points = json.load(open(f'{base}.points.json'))['points'] if os.path.exists(f'{base}.points.json') else {}
            pieces = [('whole', all_models[0], points)]
        is_gun = '/weapons/' in folder
        for piece, voxels, points in pieces:
            if not len(voxels) or piece in MOVES:
                continue
            holes += [row | {'piece': piece} for row in slots(voxels, points)]
            for side in SIDES:
                rails += [{'piece': piece, 'side': side, 'from': a, 'slots': n} for a, n in rows(voxels, side)]
            if not is_gun:
                # The first place that it has a point for is where it goes itself. The others are on it.
                own = next((at for at in PLACES if at in points), None)
                brings = any(at in points for at in ('handguard', 'cover', 'rail', 'slide', 'pump', 'tube', 'side'))
                # What has its feet far apart is on the gun itself, and not clamped to a rail.
                if own and not brings and is_clamped(voxels, points[own], PLACES[own]):
                    reaches[own] = reach(voxels, points[own], PLACES[own])
        section = next((part for part in folder.split('/')[-3:] if part in TAKES), None)
        if section:
            # Its teeth can be seen through its thin back too.
            rails = [rail for rail in rails if rail['side'] == (name if name in SIDES else 'below')]
        written += write(f'{base}.rails.json', rails, reaches)
        takes = section and {'kind': section[:7], 'many': TAKES[section]}
        write_slots(f'{base}.slots.json', holes, takes)
    print(written, 'files')


if __name__ == '__main__':
    main(sys.argv[1])
