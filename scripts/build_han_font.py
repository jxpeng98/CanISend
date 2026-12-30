#!/usr/bin/env python3
"""Rebuild the offline Han fallback from the pinned Google Fonts variable font.

Maintainers only. Run with Python 3.10 and fonttools==4.57.0. No network access.
"""
import hashlib
from pathlib import Path
import sys

from fontTools import subset
from fontTools.ttLib import TTFont
from fontTools.varLib.instancer import instantiateVariableFont

# https://github.com/google/fonts/blob/a85815a42757630ce188fdad368c2dfc444d4773/ofl/notosanssc/NotoSansSC%5Bwght%5D.ttf
SOURCE_SHA256 = "a3041811a78c361b1de50f953c805e0244951c21c5bd412f7232ef0d899af0da"
DESTINATION = Path(__file__).resolve().parents[1] / "crates/canisend-io/fonts/CanISendHan-Regular.ttf"


def main(source):
    if hashlib.sha256(source.read_bytes()).hexdigest() != SOURCE_SHA256:
        raise ValueError("unexpected Noto Sans SC source")
    font = TTFont(source, recalcTimestamp=False)
    # Keep the basic unified ideographs, kana, CJK punctuation and fullwidth forms.
    # Leave Latin shaping and fallback selection to the existing Typst fonts.
    options = subset.Options()
    options.hinting = False
    options.layout_features = []
    options.name_IDs = [0, 1, 2, 3, 4, 5, 6, 13, 14]
    options.name_languages = [0x409]
    subsetter = subset.Subsetter(options=options)
    subsetter.populate(unicodes=subset.parse_unicodes("U+3000-30FF,U+4E00-9FFF,U+FF00-FFEF"))
    subsetter.subset(font)
    instantiateVariableFont(font, {"wght": 400}, inplace=True)
    # Instantiation can retain preferred names from the original Thin master.
    names = {1: "CanISend Han", 2: "Regular", 3: "CanISend Han Regular 1.0",
             4: "CanISend Han Regular", 6: "CanISendHan-Regular",
             16: "CanISend Han", 17: "Regular"}
    for record in font["name"].names:
        if record.nameID in names:
            record.string = names[record.nameID].encode(record.getEncoding())
    font.save(DESTINATION)
    print(hashlib.sha256(DESTINATION.read_bytes()).hexdigest(), DESTINATION.name)


if __name__ == "__main__":
    main(Path(sys.argv[1]))
