"""rifle.py PACK: the bandit with a rifle in both hands. His body has the joints of the raider's, so it is the bandit's
rig with the raider's clips and left hand. Run it after both of theirs."""
import json
import shutil
import sys
from pathlib import Path

npcs = Path(sys.argv[1]) / "npcs"
bandit, raider = (json.loads((npcs / name / f"{name}.rig.json").read_text()) for name in ("bandit", "raider"))
hands = {part["name"]: part for part in raider["parts"] if part["name"].startswith("hand_")}
for part in bandit["parts"]:
    if part["name"] in hands:
        part["points"] = hands[part["name"]]["points"]
    part["model"] = part["model"].replace("bandit.vox", "bandit_rifle.vox")
(npcs / "bandit_rifle").mkdir(exist_ok=True)
(npcs / "bandit_rifle/bandit_rifle.rig.json").write_text(json.dumps(bandit | {"clips": raider["clips"]}))
# The same voxels: a rig has them beside it.
shutil.copyfile(npcs / "bandit/bandit.vox", npcs / "bandit_rifle/bandit_rifle.vox")
