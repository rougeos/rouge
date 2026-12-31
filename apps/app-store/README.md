# Software on the image

Software (`com.rougeos.Store`) runs as a sandboxed app. The package in
image 32 browses the catalog. This revision also asks the
[apps service](../../os/docs/apps-service.md) to install, update and remove
apps for the signed-in account. The canvas uses sample data.

List and Watch supply the inventory. The service manages catalog downloads.
Software hides catalogs that no longer match their source and checks List
again when the window regains focus, when Watch reports a change and once
after five minutes if the source is still unresolved. These checks never
authorize a metered download.

Look identifies the build offered for installation. If the offer changes,
review the new build before pressing Install again. The service withholds
personal permission choices from Software. The installed app's current
access is shown as unavailable when only defaults are returned.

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

The `kit.usesAppsService` declaration requests a read-only mount of the
apps service's socket. The service checks the caller for each operation
(T516). Use the declared app ID and the image's installation. A trial ID
drops the request. Check the generated metadata before signing. The launcher supplies the
[reader](../../kit/docs/app-helper.md) through `appHelper()`.

On each architecture, start from the launcher, search for a known app,
open it and switch sources. Compare Library and Updates with the local
inventory. With the service unavailable, check that Software offers a retry.
With the reader absent, installed apps must remain accessible. The signed
installation and interrupted imports are tracked in T2069.

With the management grant, install a test app from its details page,
launch it, save a document and update it on the same source. After removing
the app, check that the document remains. An install or update must leave
2 GiB free in addition to fitting the download. Check the service's
`NoRoom` result with less space and verify that no job runs twice after
an interrupted reply (T851).
