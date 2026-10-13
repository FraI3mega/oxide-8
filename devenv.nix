{
  pkgs,
  lib,
  config,
  inputs,
  ...
}:

{
  languages.rust = {
    enable = true;
    channel = "nightly";
    mold.enable = true;
  };
  scripts.r.exec = ''
    cargo run
  '';

  git-hooks.hooks.clippy.enable = true;
}
