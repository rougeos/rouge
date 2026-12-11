# Our kernel module-signing certificate, replacing freedesktop-sdk's test
# certificate through the junction (project option kernel=rouge).
#
# THROWAWAY TEST CERTIFICATE. It is generated inside the build sandbox and
# its private key is discarded, so nothing can be signed with it later.
# It exists to prove that our own certificate can go into the kernel and
# that the kernel then builds on our runners. Real signing comes later, from
# a key held outside the build.
kind: script

build-depends:
- freedesktop-sdk.bst:public-stacks/runtime-gnu.bst
- freedesktop-sdk.bst:components/openssl.bst

config:
  commands:
  - mkdir -p /tmp "%{install-root}/keys"
  - |
    openssl req -new -nodes -utf8 -sha512 -days 3650 -batch -x509 \
      -newkey rsa:4096 -subj "/CN=Rouge throwaway module signing test key/" \
      -addext "keyUsage=digitalSignature" \
      -addext "extendedKeyUsage=codeSigning" \
      -keyout /tmp/key.pem -out "%{install-root}/keys/linux-module-cert.crt"
  - rm -f /tmp/key.pem
  - openssl x509 -in "%{install-root}/keys/linux-module-cert.crt" -noout -subject -dates
