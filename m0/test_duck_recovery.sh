#!/bin/bash
# Kills the ducking process mid-duck and checks that the next start restores the volume.
cd "$(dirname "$0")/.."; B=target/release/m0-audio.exe; T="$(mktemp -d)"; J="$(cygpath -m "$T")/duck.journal"; ok=1
tone(){ "$B" tone --secs $1 > "$T/pid" & TB=$!; sleep 1; P=$(tr -d '\r\n' < "$T/pid"); }
vol(){ "$B" vol --src $P "$@" | tr -d '\r'; }
want(){ local v=$(vol); echo "$1: $v (want $2)"; awk -v a=$v -v b=$2 'BEGIN{exit !(a-b<0.01&&b-a<0.01)}' || ok=0; }
tone 14; vol --set 0.8 >/dev/null
"$B" duck --src $P --journal "$J" --hold 1; want "normal exit restores" 0.8
"$B" duck --src $P --journal "$J" --hold 20 & D=$!; sleep 1; want "ducked -12 dB" 0.201; kill -9 $D; sleep 0.3; want "after crash, still low" 0.201
"$B" recover --journal "$J"; want "next start restores" 0.8
"$B" duck --src $P --journal "$J" --hold 2 & D=$!; sleep 1; vol --set 0.1 >/dev/null; wait $D; want "user slider to 0.1 while ducked, restored to 0.1/0.251" 0.398
vol --set 0.8 >/dev/null
"$B" duck --src $P --journal "$J" --hold 20 & D=$!; sleep 1; kill -9 $D; kill -9 $TB; sleep 0.5
echo "source app closed too"; "$B" recover --journal "$J"
tone 4; echo "app reopened at $(vol)"; "$B" recover --journal "$J"; want "restored when the app comes back" 0.8
[ -e "$J" ] && { echo "journal not cleared"; ok=0; }
vol --set 1 >/dev/null; wait; rm -rf "$T"; [ $ok = 1 ] && echo PASS || { echo FAIL; exit 1; }
