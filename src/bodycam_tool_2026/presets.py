"""Named sample presets. Values are examples for the write-up."""

PRESETS = {
    'ESP': 'Preset ESP on the Bodycam page.',
    'Aimbot': 'Bodycam entry called Aimbot.',
    'No Recoil 3wc': 'No Recoil 3wc for Bodycam.',
}


def names():
    return list(PRESETS)


def get(name):
    return PRESETS[name]
# znun-ce07
