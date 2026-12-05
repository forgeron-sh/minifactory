cd /tmp/bench/deps
for d in base-axum agql juniper rusqlite sqlx seaorm diesel tonic wtransport; do
  s=$(date +%s.%N); (cd $d && cargo build -q 2>/tmp/bench/err-$d.txt); rc=$?; e=$(date +%s.%N)
  echo "$d rc=$rc $(echo "$e - $s" | bc)" >> /tmp/bench/build-times.txt
done
echo done >> /tmp/bench/build-times.txt
