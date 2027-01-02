
{ pkgs, lib, ... }:

{
  packages = with pkgs; [
    alsa-lib
    glib
    cairo
    pkg-config
    pango
    gdk-pixbuf
    gtk4
    graphene

    android-tools
    jdk17

    cargo-lambda
    postgresql
    terraform
  ];

  android = {
    enable = true;

    platforms.version = [ "35" ];
    buildTools.version = [ "35.0.1" ];

    ndk.enable = true;
  };

  languages.rust = {
    enable = true;
    channel = "stable";

    targets = [
      "aarch64-linux-android"
      "armv7-linux-androideabi"
      "x86_64-linux-android"
      "x86_64-unknown-linux-musl"
    ];
  };


  enterShell = ''
    export ANDROID_NDK_HOME="$ANDROID_NDK_ROOT"

    NDK_BIN="$ANDROID_NDK_ROOT/toolchains/llvm/prebuilt/linux-x86_64/bin"

    export CC_aarch64_linux_android="$NDK_BIN/aarch64-linux-android26-clang"
    export AR_aarch64_linux_android="$NDK_BIN/llvm-ar"

    export CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER="$NDK_BIN/aarch64-linux-android26-clang"
  '';

  env.NIX_LD_USE_RESPONSE_FILE = lib.mkForce "0";
}
