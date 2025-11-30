version=$1
echo "Building and running for version: $version"

if [ "$version" = "v1" ]; then
    cargo run --release --features v1 --target thumbv6m-none-eabi
elif [ "$version" = "v2" ]; then
    cargo run --release --features v2 --target thumbv7em-none-eabihf
else
    echo "Unknown version: $version. Choose 'v1' or 'v2'."
    exit 1
fi
