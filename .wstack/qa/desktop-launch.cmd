@echo off
cd /d C:\Users\worrr\Documents\wor
set WOR_DESKTOP_ROOT=C:\Users\worrr\Documents\wor\live-demo
set WOR_DESKTOP_PROVIDER=ollama
set WOR_DESKTOP_MODEL=lfm3:1.7b
set WOR_DESKTOP_TASK=
set WOR_DESKTOP_EVENT_LOG=C:\Users\worrr\Documents\wor\.wstack\qa\explorer-events.jsonl
C:\Users\worrr\Documents\wor\target\debug\wor-desktop.exe > .wstack\qa\explorer-out.txt 2> .wstack\qa\explorer-err.txt
