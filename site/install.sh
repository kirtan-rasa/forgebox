#!/usr/bin/env sh
set -eu

# Installs the newest ForgeBox release using the distribution's package manager.
# Compatible with: curl -f https://kirtan-rasa.github.io/forgebox/install.sh | sh

RELEASES_API="https://api.github.com/repos/kirtan-rasa/forgebox/releases?per_page=100"
INSTALL_URL="https://kirtan-rasa.github.io/forgebox/install.sh"
EXPECTED_RPM_SIGNING_FINGERPRINT="BBDD0FC7B69D4975233D6675817023604CBB61C6"

fail() {
    printf 'ForgeBox installer: %s\n' "$1" >&2
    exit 1
}

run_privileged() {
    if [ "$(id -u)" = "0" ]; then
        "$@"
    else
        command -v sudo >/dev/null 2>&1 || fail "sudo is required. Run the installer as root or install sudo."
        sudo "$@"
    fi
}

ensure_fedora_ffmpeg() {
    command -v rpm >/dev/null 2>&1 || fail "The rpm command is required to configure RPM Fusion."
    fedora_version=$(rpm -E %fedora) || fail "Could not determine the Fedora release version."
    case "$fedora_version" in
        ''|*[!0-9]*) fail "Could not determine a valid Fedora release version: $fedora_version" ;;
    esac

    if ! rpm -q rpmfusion-free-release >/dev/null 2>&1; then
        printf 'Enabling RPM Fusion Free for the full FFmpeg package...\n'
        run_privileged dnf install --assumeyes \
            "https://mirrors.rpmfusion.org/free/fedora/rpmfusion-free-release-${fedora_version}.noarch.rpm"
    fi

    if rpm -q ffmpeg-free >/dev/null 2>&1; then
        printf 'Fedora ffmpeg-free is installed. Replacing it may remove conflicting packages.\n'
        if ! prompt_yes_no "Switch to the full RPM Fusion FFmpeg build?"; then
            fail "FFmpeg replacement was cancelled. No package changes were made."
        fi
        run_privileged dnf swap ffmpeg-free ffmpeg --allowerasing </dev/tty
    else
        run_privileged dnf install --assumeyes ffmpeg
    fi
}

has_working_rembg() {
    data_home=${XDG_DATA_HOME:-"$HOME/.local/share"}
    candidate="$data_home/forgebox/rembg-venv/bin/rembg"
    if [ -x "$candidate" ] && "$candidate" --help >/dev/null 2>&1; then return 0; fi
    candidate="$HOME/.local/bin/rembg"
    if [ -x "$candidate" ] && "$candidate" --help >/dev/null 2>&1; then return 0; fi
    if command -v rembg >/dev/null 2>&1 && rembg --help >/dev/null 2>&1; then return 0; fi
    return 1
}

has_russian_ocr() {
    command -v tesseract >/dev/null 2>&1 || return 1
    tesseract --list-langs 2>/dev/null | grep -qx 'rus'
}

prompt_yes_no() {
    prompt=$1
    printf '%s [y/N] ' "$prompt" > /dev/tty
    answer=''
    IFS= read -r answer < /dev/tty || return 1
    case "$answer" in y|Y|yes|YES|Yes) return 0 ;; *) return 1 ;; esac
}

verify_fedora_rpm_signature() {
    key_file=$1
    package_file=$2
    rpm_database=$3

    if ! command -v gpg >/dev/null 2>&1; then
        printf 'GnuPG is required to verify the ForgeBox RPM signature. Installing it...\n'
        run_privileged dnf install --assumeyes gnupg2
    fi
    command -v rpmkeys >/dev/null 2>&1 || fail "The rpmkeys command is required to verify the ForgeBox package signature."

    actual_fingerprint=$(gpg --batch --with-colons --import-options show-only --import "$key_file" 2>/dev/null |
        awk -F: '$1 == "fpr" { print $10; exit }') ||
        fail "Could not read the ForgeBox RPM signing key fingerprint."
    [ "$actual_fingerprint" = "$EXPECTED_RPM_SIGNING_FINGERPRINT" ] ||
        fail "The downloaded RPM signing key has an unexpected fingerprint. Refusing to install this package."

    mkdir -p "$rpm_database" || fail "Could not create a temporary RPM key database."
    # RPM 6 may need to create its transaction lock in a fresh database path.
    # Run every operation against this private temporary database as root.
    # The system RPM database is not touched until the verified key is imported below.
    run_privileged rpm --dbpath "$rpm_database" --initdb >/dev/null ||
        fail "Could not initialise the temporary RPM key database."
    run_privileged rpm --dbpath "$rpm_database" --import "$key_file" ||
        fail "Could not import the verified ForgeBox RPM public key."

    signature_log="$TMP_DIR/rpm-signature-check.log"
    if ! run_privileged rpmkeys --dbpath "$rpm_database" --checksig --verbose "$package_file" > "$signature_log" 2>&1; then
        cat "$signature_log" >&2
        fail "The ForgeBox RPM signature is invalid. The package will not be installed."
    fi
    if ! grep -Eiq 'signature.*: OK|digests signatures OK' "$signature_log"; then
        cat "$signature_log" >&2
        fail "The RPM does not contain a verifiable signature from the ForgeBox release key."
    fi

    printf 'ForgeBox RPM signature verified (fingerprint %s).\n' "$actual_fingerprint"
}

confirm_system_install() {
    if [ ! -r /dev/tty ] || [ ! -w /dev/tty ]; then
        fail "An interactive terminal is required before system packages can be changed. Run the installer directly from a terminal."
    fi

    printf '\nForgeBox installation will make system package changes.\n' > /dev/tty
    printf 'Distribution: %s (%s)\n' "$PRETTY_NAME" "$VERSION_ID" > /dev/tty
    printf 'Package manager: %s\n' "$PACKAGE_FAMILY" > /dev/tty
    printf 'The installer may install Python, ForgeBox, and required conversion dependencies.\n' > /dev/tty
    if ! prompt_yes_no "Continue with these system changes?"; then
        fail "Installation cancelled. No packages were changed."
    fi
}

install_russian_ocr() {
    case "$PACKAGE_FAMILY" in
        fedora) run_privileged dnf install --assumeyes tesseract-langpack-rus ;;
        debian)
            run_privileged apt-get update </dev/null || return 1
            run_privileged apt-get install --yes tesseract-ocr-rus </dev/null
            ;;
        arch) run_privileged pacman -S --needed --noconfirm tesseract-data-rus ;;
    esac
}

install_rembg_backend() {
    case "$PACKAGE_FAMILY" in
        fedora)
            helper=/usr/share/doc/forgebox/install-rembg-fedora.sh
            [ -r "$helper" ] || { printf 'The Fedora rembg helper was not found: %s\n' "$helper" >&2; return 1; }
            bash "$helper" || return 1
            return 0
            ;;
        debian)
            run_privileged apt-get update </dev/null || return 1
            run_privileged apt-get install --yes python3-venv </dev/null || return 1
            ;;
        arch) run_privileged pacman -S --needed --noconfirm python || return 1 ;;
    esac

    PYTHON_BIN=$(command -v python3) || return 1
    if ! "$PYTHON_BIN" -c 'import sys; raise SystemExit(0 if (3, 11) <= sys.version_info[:2] < (3, 14) else 1)' 2>/dev/null; then
        printf 'rembg requires Python >=3.11 and <3.14. The installed python3 does not meet that requirement.\n' >&2
        return 1
    fi

    DATA_HOME=${XDG_DATA_HOME:-"$HOME/.local/share"}
    VENV_DIR="$DATA_HOME/forgebox/rembg-venv"
    mkdir -p "$DATA_HOME/forgebox" || return 1

    if [ -e "$VENV_DIR" ]; then
        if [ ! -x "$VENV_DIR/bin/python" ] || ! "$VENV_DIR/bin/python" -c 'import sys; raise SystemExit(0 if (3, 11) <= sys.version_info[:2] < (3, 14) else 1)' 2>/dev/null; then
            printf 'An existing ForgeBox rembg environment uses an incompatible Python.\n' >&2
            printf 'Remove it manually and run the installer again: %s\n' "$VENV_DIR" >&2
            return 1
        fi
    else
        "$PYTHON_BIN" -m venv "$VENV_DIR" || return 1
    fi

    if ! "$VENV_DIR/bin/python" -m pip --version >/dev/null 2>&1; then
        "$VENV_DIR/bin/python" -m ensurepip --upgrade || return 1
    fi
    "$VENV_DIR/bin/python" -m pip install --upgrade pip || return 1
    "$VENV_DIR/bin/python" -m pip install --upgrade 'rembg[cpu,cli]==2.0.87' || return 1
    "$VENV_DIR/bin/rembg" --help >/dev/null 2>&1 || return 1
    printf 'rembg is ready. Its AI model will be downloaded on first use.\n'
}

install_optional_components() {
    if [ ! -r /dev/tty ] || [ ! -w /dev/tty ]; then
        printf '\nNo interactive terminal is available. Skipping optional components.\n'
        printf 'You can rerun the ForgeBox installer from a terminal to configure them.\n'
        return 0
    fi

    printf '\nOptional ForgeBox components:\n'
    if has_working_rembg; then
        printf '  rembg: already installed.\n'
    elif prompt_yes_no 'Install rembg for AI background removal?'; then
        if install_rembg_backend; then
            printf '  rembg installation completed.\n'
        else
            printf '  Warning: rembg setup failed. ForgeBox itself is installed; you can retry later.\n' >&2
        fi
    fi

    if has_russian_ocr; then
        printf '  Russian OCR data: already installed.\n'
    elif prompt_yes_no 'Install Russian language data for Tesseract OCR?'; then
        if install_russian_ocr; then
            printf '  Russian OCR data installed.\n'
        else
            printf '  Warning: Russian OCR data could not be installed. ForgeBox itself is installed.\n' >&2
        fi
    fi
}


command -v curl >/dev/null 2>&1 || fail "curl is required."
command -v sha256sum >/dev/null 2>&1 || fail "sha256sum is required."

ARCH="$(uname -m)"
case "$ARCH" in
    x86_64)
        RPM_ARCH="x86_64"
        DEB_ARCH="amd64"
        PACMAN_ARCH="x86_64"
        ;;
    aarch64|arm64)
        RPM_ARCH="aarch64"
        DEB_ARCH="arm64"
        PACMAN_ARCH=""
        ;;
    *)
        fail "This release supports x86_64 and 64-bit ARM (aarch64) systems only. Detected: $ARCH."
        ;;
esac

[ -r /etc/os-release ] || fail "Cannot identify this Linux distribution (/etc/os-release is missing)."
# shellcheck disable=SC1091
. /etc/os-release
ID_LIKE=${ID_LIKE-}
VERSION_ID=${VERSION_ID-unknown}
PRETTY_NAME=${PRETTY_NAME-${ID-unknown}}

PACKAGE_FAMILY=""
case "${ID-}" in
    fedora)
        PACKAGE_FAMILY="fedora"
        ;;
    debian|ubuntu|linuxmint|pop|elementary)
        PACKAGE_FAMILY="debian"
        ;;
    arch|manjaro|endeavouros)
        PACKAGE_FAMILY="arch"
        ;;
    *)
        case " $ID_LIKE " in
            *" fedora "*)
                PACKAGE_FAMILY="fedora"
                ;;
            *" debian "*)
                PACKAGE_FAMILY="debian"
                ;;
            *" arch "*)
                PACKAGE_FAMILY="arch"
                ;;
            *)
                fail "Unsupported distribution: $PRETTY_NAME. Supported families: Fedora, Debian/Ubuntu, and Arch Linux."
                ;;
        esac
        ;;
esac

if [ "$ARCH" != "x86_64" ] && [ "$PACKAGE_FAMILY" = "arch" ]; then
    fail "Arch ARM packages are not published yet. ARM64 installer support is currently available for Fedora and Debian/Ubuntu."
fi

case "$PACKAGE_FAMILY" in
    fedora)
        command -v dnf >/dev/null 2>&1 || fail "DNF was not found on this Fedora-based system."
        ;;
    debian)
        command -v apt-get >/dev/null 2>&1 || fail "APT was not found on this Debian-based system."
        ;;
    arch)
        command -v pacman >/dev/null 2>&1 || fail "Pacman was not found on this Arch-based system."
        ;;
esac

confirm_system_install

if ! command -v python3 >/dev/null 2>&1; then
    printf 'Python 3 is needed to read GitHub release metadata. Installing it first...\n'
    case "$PACKAGE_FAMILY" in
        fedora)
            run_privileged dnf install --assumeyes python3
            ;;
        debian)
            run_privileged apt-get update </dev/null
            run_privileged apt-get install --yes python3 </dev/null
            ;;
        arch)
            run_privileged pacman -S --needed --noconfirm python
            ;;
    esac
fi
command -v python3 >/dev/null 2>&1 || fail "Python 3 could not be installed."

TMP_DIR="$(mktemp -d "${TMPDIR:-/tmp}/forgebox-install.XXXXXX")"
trap 'rm -rf "$TMP_DIR"' 0
trap 'exit 1' HUP INT TERM

printf 'Checking the latest ForgeBox release for %s...\n' "$PRETTY_NAME"
curl --fail --location --silent --show-error --retry 3 \
    --header 'Accept: application/vnd.github+json' \
    --header 'X-GitHub-Api-Version: 2022-11-28' \
    --user-agent 'ForgeBox-Installer' \
    --output "$TMP_DIR/releases.json" \
    "$RELEASES_API"

python3 - "$TMP_DIR/releases.json" "$PACKAGE_FAMILY" "$VERSION_ID" "$ARCH" > "$TMP_DIR/asset-info" <<'PY'
import json
import os
import re
import sys

json_path, family, version, machine = sys.argv[1:]
try:
    with open(json_path, "r", encoding="utf-8") as source:
        releases = json.load(source)
except (OSError, json.JSONDecodeError) as error:
    print(f"Could not parse GitHub release metadata: {error}", file=sys.stderr)
    sys.exit(1)

if not isinstance(releases, list):
    print("GitHub returned an unexpected release list.", file=sys.stderr)
    sys.exit(1)

releases = [release for release in releases if isinstance(release, dict)]
releases.sort(key=lambda release: release.get("published_at") or "", reverse=True)

for release in releases:
    if release.get("draft") or release.get("prerelease"):
        continue

    for asset in release.get("assets", []):
        if not isinstance(asset, dict):
            continue
        name = asset.get("name") or ""

        if machine == "x86_64":
            rpm_arch, deb_arch, pacman_arch = "x86_64", "amd64", "x86_64"
        elif machine in ("aarch64", "arm64"):
            rpm_arch, deb_arch, pacman_arch = "aarch64", "arm64", None
        else:
            print(f"Unsupported CPU architecture: {machine}", file=sys.stderr)
            sys.exit(1)

        if family == "fedora":
            matches = name.endswith(f".fc{version}.{rpm_arch}.rpm")
        elif family == "debian":
            matches = name.endswith(f"_{deb_arch}.deb")
        elif family == "arch":
            matches = pacman_arch is not None and name.endswith(f"-{pacman_arch}.pkg.tar.zst")
        else:
            matches = False

        if not matches:
            continue

        url = asset.get("browser_download_url") or ""
        release_tag = release.get("tag_name") or ""
        expected_prefix = "https://github.com/kirtan-rasa/forgebox/releases/download/"
        expected_package_url = f"{expected_prefix}{release_tag}/{name}"
        if (
            not release_tag
            or os.path.basename(name) != name
            or url != expected_package_url
        ):
            print("GitHub returned an unexpected package asset URL.", file=sys.stderr)
            sys.exit(1)

        digest = asset.get("digest") or ""
        if not re.fullmatch(r"sha256:[0-9a-fA-F]{64}", digest):
            print(
                f"The package {name} has no valid SHA-256 digest. "
                "Refusing to install an unverified file.",
                file=sys.stderr,
            )
            sys.exit(1)

        print(release.get("tag_name", "unknown"))
        print(name)
        print(url)
        print(digest.split(":", 1)[1])

        if family == "fedora":
            signing_keys = [
                candidate for candidate in release.get("assets", [])
                if isinstance(candidate, dict)
                and candidate.get("name") == "forgebox-rpm-signing-key.asc"
            ]
            if len(signing_keys) != 1:
                print(
                    "The selected Fedora release must contain exactly one ForgeBox RPM signing key.",
                    file=sys.stderr,
                )
                sys.exit(1)

            signing_key = signing_keys[0]
            key_name = signing_key.get("name") or ""
            key_url = signing_key.get("browser_download_url") or ""
            key_digest = signing_key.get("digest") or ""
            if (
                key_name != "forgebox-rpm-signing-key.asc"
                or os.path.basename(key_name) != key_name
                or key_url != f"{expected_prefix}{release_tag}/{key_name}"
                or not re.fullmatch(r"sha256:[0-9a-fA-F]{64}", key_digest)
            ):
                print("GitHub returned invalid ForgeBox RPM signing-key metadata.", file=sys.stderr)
                sys.exit(1)

            print(key_name)
            print(key_url)
            print(key_digest.split(":", 1)[1])
        else:
            print("")
            print("")
            print("")
        sys.exit(0)

print(
    f"No published ForgeBox package was found for {family} "
    f"(version {version}, architecture {machine}).",
    file=sys.stderr,
)
sys.exit(1)
PY

RELEASE_TAG="$(sed -n '1p' "$TMP_DIR/asset-info")"
PACKAGE_NAME="$(sed -n '2p' "$TMP_DIR/asset-info")"
PACKAGE_URL="$(sed -n '3p' "$TMP_DIR/asset-info")"
EXPECTED_SHA256="$(sed -n '4p' "$TMP_DIR/asset-info")"
RPM_KEY_NAME="$(sed -n '5p' "$TMP_DIR/asset-info")"
RPM_KEY_URL="$(sed -n '6p' "$TMP_DIR/asset-info")"
RPM_KEY_SHA256="$(sed -n '7p' "$TMP_DIR/asset-info")"

[ -n "$RELEASE_TAG" ] || fail "GitHub did not provide a release tag."
[ -n "$PACKAGE_NAME" ] || fail "GitHub did not provide a package filename."
[ -n "$PACKAGE_URL" ] || fail "GitHub did not provide a package URL."
[ -n "$EXPECTED_SHA256" ] || fail "GitHub did not provide a package digest."
if [ "$PACKAGE_FAMILY" = "fedora" ]; then
    [ "$RPM_KEY_NAME" = "forgebox-rpm-signing-key.asc" ] || fail "The selected Fedora release has no ForgeBox RPM signing key."
    [ -n "$RPM_KEY_URL" ] || fail "GitHub did not provide the RPM signing-key URL."
    [ -n "$RPM_KEY_SHA256" ] || fail "GitHub did not provide the RPM signing-key digest."
fi

PACKAGE_PATH="$TMP_DIR/$PACKAGE_NAME"
printf 'Selected release: %s\nPackage: %s\nDownloading and verifying SHA-256...\n' "$RELEASE_TAG" "$PACKAGE_NAME"
curl --fail --location --silent --show-error --retry 3 \
    --output "$PACKAGE_PATH" "$PACKAGE_URL"

[ -s "$PACKAGE_PATH" ] || fail "The downloaded package is empty."
ACTUAL_SHA256="$(sha256sum "$PACKAGE_PATH" | awk '{print $1}')"
[ "$ACTUAL_SHA256" = "$EXPECTED_SHA256" ] || fail "SHA-256 verification failed. The package will not be installed."
printf 'SHA-256 verified.\n'

if [ "$PACKAGE_FAMILY" = "fedora" ]; then
    RPM_KEY_PATH="$TMP_DIR/$RPM_KEY_NAME"
    printf 'Downloading the matching ForgeBox RPM signing key...\n'
    curl --fail --location --silent --show-error --retry 3 \
        --output "$RPM_KEY_PATH" "$RPM_KEY_URL"
    [ -s "$RPM_KEY_PATH" ] || fail "The downloaded RPM signing key is empty."
    ACTUAL_KEY_SHA256="$(sha256sum "$RPM_KEY_PATH" | awk '{print $1}')"
    [ "$ACTUAL_KEY_SHA256" = "$RPM_KEY_SHA256" ] || fail "RPM signing-key SHA-256 verification failed."
    printf 'RPM signing-key SHA-256 verified.\n'
fi

printf '\nInstalling ForgeBox with the native package manager...\n'
printf 'The package manager will install ForgeBox and its declared dependencies. sudo may ask for your password.\n'

case "$PACKAGE_FAMILY" in
    fedora)
        verify_fedora_rpm_signature "$RPM_KEY_PATH" "$PACKAGE_PATH" "$TMP_DIR/rpmdb"
        printf 'Adding the verified ForgeBox release key to the system RPM trust store...\n'
        run_privileged rpm --import "$RPM_KEY_PATH"
        ensure_fedora_ffmpeg
        run_privileged dnf install --assumeyes "$PACKAGE_PATH"
        ;;
    debian)
        run_privileged apt-get update </dev/null
        run_privileged apt-get install --yes "$PACKAGE_PATH" </dev/null
        ;;
    arch)
        if ! run_privileged pacman -U --noconfirm "$PACKAGE_PATH"; then
            printf '\nPacman could not resolve the package dependencies. Arch systems should be fully updated before installing packages.\n' >&2
            printf 'Run: sudo pacman -Syu\nThen rerun the ForgeBox installer.\n' >&2
            exit 1
        fi
        ;;
esac

printf '\nForgeBox %s was installed successfully.\n' "$RELEASE_TAG"
printf 'Launch it from your application menu or run: forgebox\n'
install_optional_components
