"""Check correspondence between source functions, rejections, index and run."""
import ast
from pathlib import Path
import re

manifest = ast.parse(Path('tools/money-mutations.py').read_text())
cases = ast.literal_eval(next(node.value for node in manifest.body if isinstance(node, ast.Assign)))
run = Path('checks/money-differential.log').read_text().splitlines()
tested = set(run[2].split())
index = Path('PROVED.md').read_text().split('## Wallet arithmetic')[1]
assert run[1] == f'{len(tested)} functions matched on 100000 random rows plus 2048 boundary rows each'
for crate, rows in cases.items():
    source = Path(crate, 'src/lib.rt').read_text()
    assert source.startswith('#![total]')
    assert set(re.findall(r'pub fn (\w+)', source)) == {name for name, *_ in rows}
    for name, old, new in rows:
        tested.remove(name if name != 'cap' else crate + '.cap')
        path = Path('checks', f'{crate}-{name}.log')
        assert index.count(str(path)) == 1
        log = path.read_text()
        assert log.startswith(f'{old} -> {new}\n')
        assert f'error: `{name}` has goals' in log or 'the goal does not follow' in log
        function = source.split('fn ' + name + '(')[1].split('\n}')[0]
        contract, body = function.split('\n{',1)
        assert old != new and old not in contract and old in body
    print(crate, len(rows), 'functions indexed, mutations rejected and outputs compared')
assert not tested
