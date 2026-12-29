# Software on the image

Software (`com.rougeos.Store`) runs as a sandboxed app. The first version
browses the local catalog, lists installed apps and shows available updates.
It uses List and Watch for the inventory and Text and Art for catalog data.
Reload rereads local data. The app does not ask sources to refresh, fetch
permission reports or change installed apps. Management actions in the canvas
use sample data.

## Build the package

Follow the [app delivery recipe](../../os/docs/app-delivery.md#what-a-real-apps-element-changes)
and [the test element](../../os/elements/delivery/test-app.bst). Use the same
source revision as the framework and check it against the node host's
`source-commit`. Stage the framework under `/delivery/framework` and
[the reader and its licenses](../../os/elements/delivery/app-store-catalog-reader.bst)
under `/delivery/catalog-reader`. Use the element's offline Node modules,
esbuild and catalog tools. The app declaration and icon are already here.

Use these build commands in the element. BuildStream supplies `%{kitbuild}`
and the target architecture (`aarch64` or `x86_64`). The Kit command builds
the bundle and checks the package.

```sh
set -eu
node os-launcher/node-modules.mjs . "%{kitbuild}/node_modules"
(
  cd apps/app-store
  node ../../kit/packages/cli/node/cli.mjs package \
    --framework /delivery/framework/framework.json \
    --arch "%{arch}" --out ../../flatpak \
    --helper /delivery/catalog-reader/catalog-reader \
    --helper-licenses /delivery/catalog-reader/licenses
)
python3 -I os-catalogue/app-catalogue icons flatpak com.rougeos.Store
```

The element installs the contents of `flatpak/`. The package includes
`files/lib/app/bin/catalog-reader` and its licenses. Software needs no
personal folders. The catalog index lives in the app's own cache.

## Check the installed app

The `kit.usesAppsService` declaration requests the apps service's read-only
socket. Use the declared app ID. A trial ID drops the request. Check the
generated metadata before signing. The image must also grant access to
Software (T516) before it can read a catalog. The launcher supplies the
[reader](../../kit/docs/app-helper.md) through `appHelper()`.

On each architecture, start from the launcher, search for a known app,
open it and switch sources. Compare Library and Updates with the local
inventory. With the service unavailable, check that Software offers a retry.
With the reader absent, installed apps must remain accessible. The signed
installation and interrupted imports are tracked in T2069.
