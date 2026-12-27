# Inside the tests' own Flatpak app (integrity G7, task T131): the file and the
# version that fontconfig there gives for the emoji family. The runtime has no
# preferences of its own: these are the lines a real one has for the system's
# fonts.
echo '<?xml version="1.0"?><!DOCTYPE fontconfig SYSTEM "urn:fontconfig:fonts.dtd"><fontconfig><cachedir>/run/host/fonts-cache</cachedir><include>/run/host/font-dirs.xml</include><cachedir>/tmp/fonts</cachedir></fontconfig>' > /tmp/fonts.conf
FONTCONFIG_FILE=/tmp/fonts.conf fc-match -f 'emoji=%{file}|%{fontversion}\n' 'Noto Color Emoji'
