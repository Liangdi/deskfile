
dev:
    cargo run

build:
    cargo build


release:
    cargo build --release

install:
    cargo install --path ./


release-patch:
    cargo release patch --no-publish --execute

release-minor:
    cargo release minor --no-publish --execute

release-major:
    cargo release major --no-publish --execute
