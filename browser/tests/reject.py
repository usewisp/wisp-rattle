"""Regression tests for failing at translation time, including cold code."""
import io
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]/'tools'))
import lift

class Reject(unittest.TestCase):
    def setUp(self):
        lift.out=io.StringIO()
        lift.names={1:'driver::entry', 256:'unknown::call'}
        lift.keep={1}
        lift.leaves=set()
        lift.level=5
        lift.seq=0

    def reject(self,*ops):
        lift.code={1:[(i,k,args) for i,(k,*args) in enumerate(ops,1)]}
        with self.assertRaises(ValueError):
            lift.translate(1)

    def test_unsupported(self):
        self.reject(('syscall',),('ret',))
        self.reject(('ret',),('mystery',))
        self.reject(('imul','rdx'),('ret',))
        self.reject(('vpshufd','xmm0','xmm1','0x11'),('ret',))
        self.reject(('bt','QWORD PTR [rdi]','rcx'),('ret',))

    def test_calls(self):
        self.reject(('call','100'),('ret',))
        self.reject(('jmp','100'))
        self.reject(('call','200'),('ret',))
        self.reject(('jmp','rax'))
        self.reject(('call','QWORD PTR [rax]'),('ret',))
        self.reject(('test','rax','rax'),('jne','4'),('ret',),('call','100'),('ret',))

    def test_state(self):
        self.reject(('shl','rdi','0x1'),('mov','rax','rdx'),('setb','al'),('ret',))
        self.reject(('imul','rax','rbx'),('je','3'),('ret',))
        self.reject(('vmovups','YMMWORD PTR [rdi]','ymm0'),('ret',))
        self.reject(('cmp','rax','rbx'),('je','4'),('div','rsi'),('jne','5'),('ret',))

if __name__=='__main__':
    unittest.main()
