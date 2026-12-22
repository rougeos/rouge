# The template app, then an app made from it by kit-react create, built by its own npm run build,
# started as it ships and driven: it opens, adds notes and removes one (T244).
part template 4
run() { timeout 600 bash packages/cli/test/template.sh; }
