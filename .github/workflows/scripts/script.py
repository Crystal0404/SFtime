import tomllib
from pathlib import Path

TARGET_PATH = Path("./target/release")
CARGO_FILE = Path("./Cargo.toml")


def main():
    with CARGO_FILE.open("rb") as f:
        data = tomllib.load(f)

    version = data["package"]["version"]
    file_iter = TARGET_PATH.rglob("*.exe")
    exe_file = next(file_iter)
    Path("./.output").mkdir(parents=True, exist_ok=True)
    exe_file.replace(f"./.output/SFTime_v{version}.exe")


if __name__ == "__main__":
    main()
