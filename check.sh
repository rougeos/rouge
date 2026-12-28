# Does it start, keep a shell, and give the screen back?
Z=$1
export ZMX_DIR=/tmp/z SHELL=/bin/bash TERM=xterm-256color LANG=C.UTF-8
$Z --version
tmux new-session -d -s a -x 80 -y 24 "$Z attach t bash --norc"; sleep 3
tmux send-keys -t a 'for i in $(seq 1 60); do echo line-$i; done; X=kept' Enter; sleep 2
printf 'before:\n'; tmux capture-pane -p -t a -S - | grep -c '^line-'
tmux kill-session -t a; sleep 2
$Z list
tmux new-session -d -s b -x 80 -y 24 "$Z attach t"; sleep 3
tmux send-keys -t b 'echo still-$X' Enter; sleep 2
tmux capture-pane -p -t b -S - > /tmp/b
n=$(grep -c '^line-' /tmp/b); echo "lines given back: $n"
grep -q '^still-kept' /tmp/b && echo "CHECK shell kept: yes" || echo "CHECK shell kept: no"
[ "$n" = 60 ] && echo "CHECK screen and history back: yes" || echo "CHECK screen and history back: no"
