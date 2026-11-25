#!/usr/bin/env bash
# Review 1 of MIS-0022: the attacks on 346325e. Usage: attack.sh <minifactory binary> <seed binary>
# <seed> is seed.rs built in a scratch crate that depends on minifactory-model and
# minifactory-store by path: `seed <repo> mission`, `seed <repo> session <MIS> <role>`,
# `seed <repo> end <SES>`.
set -u
MF=$1; AT=$2; W=$(mktemp -d); cd "$W"
git init -q --bare auth.git && git clone -q auth.git a && git clone -q auth.git b
for c in a b; do (cd $c && git config user.email t@t && git config user.name t && git commit -q --allow-empty -m init); done
(cd a && git push -q origin HEAD && $MF init)
M=$($AT a mission); S1=$($AT a session "$M" coder)
cd a && $MF sync
# 8 asks at once from one session: 8 distinct identifiers.
for i in 1 2 3 4 5 6 7 8; do MINIFACTORY_ROLE=coder MINIFACTORY_SESSION=$S1 $MF question ask "q$i" & done; wait
# 6 answers at once to QST-0001: one wins, five refused naming when.
for i in 1 2 3 4 5 6; do $MF question answer QST-0001 "ans$i" & done; wait
$MF sync
# Answered on clone b, synced: gone from a's inbox.
cd ../b && $MF init && $MF sync && $MF question answer QST-0002 "from b" && $MF sync
cd ../a && $MF sync && $MF inbox
# The same question answered on both clones: the second sync reports the divergence.
$MF question answer QST-0003 "from a"; (cd ../b && $MF sync && $MF question answer QST-0003 "from b")
$MF sync; (cd ../b && $MF sync); $MF log QST-0003
# Ended session, the human with a session, bogus markers.
$AT . end "$S1"; MINIFACTORY_ROLE=coder MINIFACTORY_SESSION=$S1 $MF question ask late
MINIFACTORY_SESSION=$S1 $MF question ask x
MINIFACTORY_ROLE=human $MF question answer QST-0004 y; MINIFACTORY_ROLE= $MF question answer QST-0004 y
$MF search q3; $MF search q3 --type questions
