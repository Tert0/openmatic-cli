{
  inputs = {
    nixpkgs.url = "github:nixos/nixpkgs/nixos-unstable";
  };

  outputs =
    { self, nixpkgs }:
    let
      inherit (nixpkgs) lib;

      systems = [
        "x86_64-linux"
        "aarch64-linux"
      ];
      eachSystem = f: (lib.genAttrs systems f);
    in
    {
      packages = eachSystem (
        system:
        let
          pkgs = nixpkgs.legacyPackages.${system};
          openmatic-cli = pkgs.callPackage ./default.nix { };
        in
        {
          default = openmatic-cli;
          inherit openmatic-cli;
        }
      );
    };
}
