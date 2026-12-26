#!/usr/bin/env python3
"""Rebuilds src/lib/catalog.json, public/assets/apps and public/assets/shots.

The texts and screenshots come from the metainfo of each project, which must be
beside this one, and the icons from soplos-artwork. Needs ImageMagick.

    python3 -I tools/catalog.py
"""
import glob
import json
import os
import shutil
import subprocess
import xml.etree.ElementTree as ET

PANEL = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
ROOT = os.path.dirname(PANEL)
ARTWORK = f"{ROOT}/soplos-artwork"
CATALOG = f"{PANEL}/src/lib/catalog.json"
LANGS = ["en", "es", "de", "fr", "it", "pt", "ro", "ru"]
XL = "{http://www.w3.org/XML/1998/namespace}lang"

# id, project, group, desktop, boot loader, folder of the icon in soplos-artwork
APPS = [
    ("store", "soplos-software-center", "system", None, None, "soplos-store"),
    ("welcome", "soplos-welcome-3.0", "system", None, None, "soplos-welcome-3.0"),
    ("kernel-installer", "soplos-kernel-installer-3.0", "system", None, None, "soplos-kernel-installer-3.0"),
    ("repo-selector", "soplos-repo-selector-3.0", "system", None, None, "soplos-repo-selector-3.0"),
    ("system-service", "soplos-system-service-3.0", "system", None, None, "soplos-system-service-3.0"),
    ("sys-cleaner", "soplos-sys-cleaner-3.0", "system", None, None, "soplos-sys-cleaner-3.0"),
    ("appimage-manager", "soplos-appimage-manager-3.0", "system", None, None, "soplos-appimage-manager-3.0"),
    ("webapp-manager", "soplos-webapp-manager-3.0", "system", None, None, "soplos-webapp-manager-3.0"),
    ("gaming-panel", "soplos-gaming-panel-3.0", "system", None, None, "soplos-gaming-panel"),
    ("terminal", "soplos-terminal", "system", None, None, "soplos-terminal"),
    ("plymouth-manager", "soplos-plymouth-manager-3.0", "desktop", None, None, "soplos-plymouth-manager-3.0"),
    ("theme-manager", "soplos-theme-manager-3.0", "desktop", "xfce", None, "soplos-theme-manager-3.0"),
    ("look-manager", "soplos-look-manager-3.0", "desktop", "kde", None, "soplos-look-manager"),
    ("layout-switcher", "soplos-layout-switcher-3.0", "desktop", "gnome", None, "soplos-layout-switcher-3.0"),
    ("sway-ricing", "soplos-sway-ricing", "desktop", "sway", None, "sway-ricing"),
    ("sway-settings", "soplos-sway-settings", "desktop", "sway", None, "sway-settings"),
    ("grub-editor", "soplos-grub-editor-3.0", "boot", None, "grub", "soplos-grub-editor-3.0"),
    ("limine-editor", "soplos-limine-editor", "boot", None, "limine", "soplos-limine-editor-3.0"),
    ("systemd-boot-editor", "soplos-systemd-boot-editor", "boot", None, "systemd-boot", "soplos-systemd-boot-editor-3.0"),
    ("iso-builder", "soplos-iso-builder-3.0", "dev", None, None, "soplos-iso-builder-3.0"),
    ("repo-manager", "soplos-repo-manager-3.0", "dev", None, None, "soplos-repo-manager-3.0"),
    ("linux-installer", "soplos-linux-installer-3.0", "live", None, None, "soplos-linux-installer"),
    ("welcome-live", "soplos-welcome-live-3.0", "live", None, None, "soplos-welcome-live-3.0"),
]


def project_dir(project):
    """The folder of a project: beside this one, or among the apps of soplos-desktop."""
    for folder in (f"{ROOT}/{project}", f"{ROOT}/soplos-desktop/apps/{project}"):
        if os.path.isdir(folder):
            return folder
    raise SystemExit(f"{project}: project not found beside {PANEL}")


def clean(text):
    return " ".join((text or "").split())


def magick(source, target, *options):
    subprocess.run(["magick", source, *options, target], check=True)


def main():
    with open(CATALOG, encoding="utf-8") as file:
        previous = {app["id"]: app for app in json.load(file)}
    catalog = []
    for app_id, project, group, desktop, bootloader, artwork in APPS:
        folder = project_dir(project)
        path = glob.glob(f"{folder}/src-tauri/resources/appstream/*.metainfo.xml")[0]
        root = ET.parse(path).getroot()

        summary = {s.get(XL, "en"): clean(s.text) for s in root.findall("summary")}
        # The whole description: paragraphs and list items, per language.
        blocks = {}
        for node in root.find("description").iter():
            if node.tag in ("p", "li"):
                text = clean("".join(node.itertext()))
                blocks.setdefault(node.get(XL, "en"), []).append({"item": node.tag == "li", "text": text})

        text = {}
        for lang in LANGS:
            # A metainfo in English only keeps the translations already here.
            kept = previous.get(app_id, {}).get("text", {}).get(lang)
            if lang in summary and lang in blocks:
                text[lang] = {"summary": summary[lang], "body": blocks[lang]}
            elif kept and kept["summary"] != summary["en"]:
                text[lang] = kept
            else:
                print(f"{app_id}: no {lang} translation")
                text[lang] = {"summary": summary["en"], "body": blocks["en"]}

        # The screenshots, smaller, in the order and with the captions of the metainfo.
        folder = f"{folder}/src-tauri/resources/screenshots"
        listed = []
        for shot in root.findall("screenshots/screenshot"):
            image = f"{folder}/{clean(shot.findtext('image')).rsplit('/', 1)[-1]}"
            if os.path.isfile(image):
                listed.append((image, {c.get(XL, "en"): clean(c.text) for c in shot.findall("caption")}))
        if not listed:
            listed = [(image, {}) for image in sorted(glob.glob(f"{folder}/*.png") + glob.glob(f"{folder}/*.jpg"))]

        shots = []
        target = f"{PANEL}/public/assets/shots/{app_id}"
        shutil.rmtree(target, ignore_errors=True)
        os.makedirs(target)
        for number, (image, captions) in enumerate(listed, 1):
            magick(image, f"{target}/{number}.jpg", "-resize", "900x900>", "-background", "#1e1e22", "-flatten", "-quality", "84")
            shots.append({lang: captions.get(lang, captions.get("en", "")) for lang in LANGS})
        print(f"{app_id}: {len(shots)} screenshots")

        # An app without a folder in soplos-artwork keeps the icon it has.
        icons = glob.glob(f"{ARTWORK}/{artwork}/*.png")
        if icons:
            magick(icons[0], f"PNG32:{PANEL}/public/assets/apps/{app_id}.png", "-resize", "128x128")
        elif not os.path.isfile(f"{PANEL}/public/assets/apps/{app_id}.png"):
            raise SystemExit(f"{app_id}: no icon in soplos-artwork/{artwork}")

        catalog.append({
            "id": app_id,
            "package": f"soplos-{app_id}",
            "name": clean(root.findtext("name")).removeprefix("Soplos "),
            "group": group,
            "desktop": desktop,
            "bootloader": bootloader,
            "text": text,
            "shots": shots,
        })

    with open(CATALOG, "w", encoding="utf-8") as file:
        json.dump(catalog, file, ensure_ascii=False, indent=1)
    print(f"{len(catalog)} applications")


if __name__ == "__main__":
    main()
