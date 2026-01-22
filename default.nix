{
  lib,
  stdenv,
  rustPlatform,
  installShellFiles,
}:
let
  cargoToml = lib.importTOML ./Cargo.toml;
in
rustPlatform.buildRustPackage (finalAttrs: {
  pname = cargoToml.package.name;
  version = cargoToml.package.version;

  src = lib.cleanSource ./.;

  cargoLock.lockFile = ./Cargo.lock;

  nativeBuildInputs = [ installShellFiles ];

  postInstall = lib.optionalString (stdenv.buildPlatform.canExecute stdenv.hostPlatform) ''
    mkdir -p $out/etc/udev/rules.d
    cp ${./udev/72-openmatic.rules} $out/etc/udev/rules.d/72-openmatic.rules

    installShellCompletion --cmd openmatic-cli \
      --bash <($out/bin/openmatic-cli completions bash) \
      --fish <($out/bin/openmatic-cli completions fish) \
      --zsh <($out/bin/openmatic-cli completions zsh)
  '';

  RUSTC_BOOTSTRAP = true;

  meta = {
    description = "FOSS Configuration tool for PROGmatic-compatible heating thermostats";
    homepage = "https://codeberg.org/Tert0/openmatic-cli";
    license = lib.licenses.gpl3Only;
    mainProgram = "openmatic-cli";
  };
})
