#! /bin/env bash

NAME='image-process';
TARGET_DIR=${HOME}/.local/bin/;

cargo build --release;
mv -v ./target/release/${NAME} ${TARGET_DIR}/;
