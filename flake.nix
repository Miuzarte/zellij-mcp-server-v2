{
  description = "Zellij MCP Server";

  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";

  outputs =
    { self, nixpkgs }:
    let
      systems = [
        "x86_64-linux"
        "aarch64-linux"
        "x86_64-darwin"
        "aarch64-darwin"
      ];
      forAllSystems = nixpkgs.lib.genAttrs systems;
    in
    {
      packages = forAllSystems (
        system:
        let
          pkgs = import nixpkgs { inherit system; };
          manifest = builtins.fromTOML (builtins.readFile ./Cargo.toml);
          package = pkgs.rustPlatform.buildRustPackage {
            pname = manifest.package.name;
            version = manifest.package.version;

            src = pkgs.lib.fileset.toSource {
              root = ./.;
              fileset = pkgs.lib.fileset.unions [
                ./Cargo.lock
                ./Cargo.toml
                ./src
              ];
            };

            cargoLock.lockFile = ./Cargo.lock;

            nativeBuildInputs = [
              pkgs.makeWrapper
              pkgs.perl
            ];

            postInstall = ''
              wrapProgram "$out/bin/zms" \
                --prefix PATH : ${pkgs.lib.makeBinPath [ pkgs.zellij ]}
            '';

            meta = {
              description = "MCP server for controlling Zellij";
              license = pkgs.lib.licenses.mit;
              mainProgram = "zms";
              platforms = pkgs.lib.platforms.unix;
            };
          };
        in
        {
          default = package;
          zellij-mcp-server = package;
        }
      );

      apps = forAllSystems (system: {
        default = {
          type = "app";
          program = "${self.packages.${system}.default}/bin/zms";
          meta.description = "Run Zellij MCP Server";
        };
      });
    };
}
