"""One false implementation per money contract. Run alone after building .dev."""
import os
import subprocess
import sys
from pathlib import Path

cases = {
'fees': [
('withdrawal','price <= 200_000','price < 200_000'),
('basis','value > 0','value > 1'),
('capacity','>= minimum as','> minimum as'),
('reviewed','rate <= 3_500_000','rate < 3_500_000'),
('compute','    (units * 6 + 4','    (units * 6 + 3'),
('sized','5_250_000u128','5_250_001u128'),
('debit','5_000u128','5_001u128'),
('routed','2_750_000','2_750_001'),
('change','if now < cliff','if now <= cliff'),
('quote','size - desired > ceiling','size - desired >= ceiling'),
('band','bps == 50','bps == 51'),
('charge','/ 10_000','/ 10_001'),
('split','u128 * 30 /','u128 * 29 /'),
('transfers','b == 0','b == 1'),
('budget','* 10_000','* 9_999'),
('tier','locked >= 250 ','locked > 250 '),
('upgrade','tier(more_h, more_l)','tier(h, more_l)'),
('provider','+ rent as u64','+ 0'),
('gross','(q + 1) as u64','(q + 2) as u64'),
('needed','owed > least','owed >= least'),
('priority','999_999','999_998'),
('choice','now < 1_795','now <= 1_795'),
('speed','45_000_000_000','44_000_000_000'),
('vest','now < cliff','now <= cliff'),
('locked','left as u64','0'),
('eligible','3_600','3_599')],
'triggers': [
('valid','tp < 500','tp <= 500'),
('moved','* 10_000','* 10_001'),
('pick','if stop','if take'),
('wide','low % b','low % 1'),
('exits','b >= d','b > d'),
('net_hint','>= target','> target'),
('net','+ 250_000','+ 250_001'),
('hit','a <= b','a < b'),
('floor','l as u128 - 1','l as u128 - 0'),
('approved','minimum >= floor','minimum > floor'),
('divisor','{ a } else','{ 1 } else'),
('cap','10_000 + slip','10_001 + slip'),
('market','10_000_000_000_000','10_000_000_000_001'),
('cents','lo * m + d / 2','lo * m + d / 3')],
'amounts': [
('precision','whole <= 20','whole < 20'),
('display','q + 1','q + 0'),
('lamports','raw < 9_007','raw <= 9_007'),
('minimum','slip > 1_000','slip >= 1_000'),
('limited','limit > quote','limit >= quote'),
('within','limit > quote','limit >= quote'),
('sale','/ 10_000','/ 10_001'),
('scale','    scaled','    q'),
('parse','+ fraction as u128','+ 0'),
('format','raw % unit as u128','raw % 1u128'),
('trade','raw > 0','raw > 1')],
'schedule': [
('deadline','begin > now','begin >= now'),
('fits','required <= net','required < net'),
('rounds','i < count %','i <= count %'),
('leg','30_000_000','30_000_001'),
('cap','* k as u128','* 1'),
('timing','j as u64 * step','i as u64 * step'),
('terms','count <= 30','count < 30')]
}

for crate, entries in cases.items():
    for name, old, new in entries:
        if sys.argv[1:] and name not in sys.argv[1:] and crate not in sys.argv[1:]:
            continue
        subprocess.run([sys.executable, '-B', 'tools/mutate.py', name, old, new],
                       env=dict(os.environ, CRATE=crate), check=True, stdout=subprocess.DEVNULL)
        log = Path(f'checks/{crate}-{name}.log').read_text()
        if 'the goal does not follow' not in log and (f'error: `{name}` has goals' not in log or 'goal ' not in log):
            raise RuntimeError(log[:500])
        print(crate, name, 'rejected', flush=True)
