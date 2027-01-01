"""Prove that the installed app shows its first page, not only an empty window."""
from pathlib import Path
import subprocess
import sys

EXPECTED = 'Welcome to PCB Architect'  # Text recognition mixes up the letters of "AI".
EXPECTED_FOLDERS = 4


def text_of(image):
    large = image.with_suffix('.large.png')
    # ImageMagick 6 has convert, version 7 has magick. Ubuntu installs the first one.
    subprocess.run(['convert', str(image), '-resize', '200%', str(large)], check=True)
    return ' '.join(subprocess.check_output(['tesseract', str(large), '-', '--psm', '11'], text=True).split())


def main(root):
    folders = sorted(path for path in root.iterdir() if path.is_dir())
    failed = len(folders) != EXPECTED_FOLDERS
    print(f'::notice title=Screens::{len(folders)} of {EXPECTED_FOLDERS} systems sent results')
    for folder in folders:
        images = sorted(folder.glob('screen-?.png'))
        texts = [text_of(image) for image in images]
        found = any(EXPECTED.lower() in text.lower() for text in texts)
        failed |= not found
        sample = (texts[0] if texts else 'no screenshot')[:900].replace('%', '%25')
        print(f"::{'notice' if found else 'error'} title={folder.name}::{'Page is visible' if found else 'Page text not found'}: {sample}")
    return 1 if failed else 0


if __name__ == '__main__':
    sys.exit(main(Path(sys.argv[1])))
