// Differential protocol. Each numeric field is a little-endian u128.
use std::io::{self, Read, Write};

fn read() -> u128 {
    let mut bytes = [0u8;16];
    io::stdin().read_exact(&mut bytes).unwrap();
    u128::from_le_bytes(bytes)
}
fn word() -> u64 { read() as u64 }
fn flag() -> bool { word() != 0 }
fn put(x: u128) { io::stdout().write_all(&x.to_le_bytes()).unwrap(); }

fn pricing() {
    put(fees::withdrawal(word(),flag(),word(),flag(),word(),flag()) as u128);
    put(fees::basis(word(),flag()) as u128);
    put(fees::capacity(word(),word(),word()) as u128);
    put(fees::reviewed(word(),word() as u32,word() as u32) as u128);
    put(fees::compute(word()) as u128);
    put(fees::band(word() as u16,flag(),flag()) as u128);
    let amount = word();
    let bps = word() as u16;
    assert!(bps <= 10000);
    put(fees::charge(amount,bps) as u128);
    let (t,b) = fees::split(amount);
    put(t as u128);
    put(b as u128);
    let base = word();
    assert!(base > 0 && base < 9007199254740992);
    let (x,y,n) = fees::transfers(base,bps);
    put(x as u128);
    put(y as u128);
    put(n as u128);
    put(fees::budget(amount,bps) as u128);
    let (h,l,h2,l2) = (word(),word(),word(),word());
    assert!(h <= h2 && l <= l2);
    let rate = fees::tier(h,l);
    put(rate as u128);
    put(fees::upgrade(h,l,h2,l2) as u128);
    assert!(rate > 0 && rate <= 50);
    put(fees::choice(word(),word(),rate) as u128);
    let (gross,need,rate,rent) = (word(),word(),word() as u32,word() as u32);
    assert!(gross < 9007199254740992 && need > 0 && need < 9007199254740992);
    assert!(rate <= 3500000 && rent <= 6000000);
    put(fees::provider(gross,rate,rent) as u128);
    let g = fees::gross(need,rate,rent);
    put(if g >= 9007199254740992 { 0 } else { g as u128 });
    put(fees::needed(need,word()));
    put(fees::quote(need,read(),word(),rate,rent) as u128);
    put(fees::priority(word(),word()));
    let units = word();
    assert!(units > 0);
    put(fees::speed(flag(),units,word()) as u128);
    let (balance,rent,speed,extra,cap) = (word(),word() as u32,word() as u32,word(),word());
    put(fees::sized(balance,rent,speed,extra,cap,bps) as u128);
    let (buy,input,output,tip,priority) = (flag(),word(),word(),word(),word());
    put(fees::debit(buy,input,output,bps,rent as u64,tip,priority));
    let (debit,floor) = fees::routed(buy,input,output,bps,balance,rent as u64,extra);
    put(debit);
    put(floor);
}

fn locks() {
    let cliff = word();
    let (freq,periods,initial,step,now) = (word(),word(),word(),word(),word());
    let (total,out) = fees::vest(cliff,freq,periods,initial,step,now);
    put(fees::change(cliff,freq,periods,now));
    put(total);
    put(out);
    let left = fees::locked(total,out,word(),word());
    put(left as u128);
    put(fees::eligible(word(),cliff,word(),left) as u128);
}

fn orders() {
    put(triggers::valid(flag(),word() as u32,flag(),word() as u16,flag(),word(),word() as u16,word() as u16) as u128);
    let (v,n,l,t) = (word(),word(),word(),word());
    let (tp,sl) = (word() as u32,word() as u16);
    assert!(tp > 0 && tp <= 1000000 && sl > 0 && sl <= 9500);
    let (hi,lo) = triggers::wide(l as u128 * n as u128,10000 + tp);
    put(hi);
    put(lo as u128);
    let (take,stop) = triggers::exits(v,n,l,t,tp,sl);
    put(take as u128);
    put(stop as u128);
    put(triggers::net_hint(v,n,word() as u16,word()) as u128);
    let (debit,ok) = triggers::net(word(),word(),word(),word(),flag(),word(),word(),word());
    put(debit);
    put(ok as u128);
    put(triggers::pick(stop,ok) as u128);
    let (below,l,t,input,out) = (flag(),word(),word(),word(),word());
    assert!(l > 0 && t > 0);
    put(triggers::divisor(l as u128,t as u128));
    put(triggers::hit(below,l,t,input,out) as u128);
    let (x,y) = triggers::cap(below,l,t,word() as u16);
    put(x);
    put(y);
    let buy = word();
    assert!(buy > 0);
    put(triggers::floor(buy,l,t));
    let factor = word() as u32;
    assert!(factor > 0);
    let (x,y) = triggers::moved(buy,t,factor);
    put(x);
    put(y);
    put(triggers::approved(word(),word(),read(),read(),read()) as u128);
    let c = word();
    assert!(c > 0);
    let (a,b) = triggers::market(c,word(),word());
    put(a);
    put(b);
    put(triggers::cents(l,t,word() as u32,word()));
}

fn values() {
    put(amounts::precision(flag(),word() as u32,flag(),word() as u32,word() as u8,flag()) as u128);
    let (q,s,f) = (word(),word() as u16,read());
    put(amounts::minimum(q,s) as u128);
    put(amounts::limited(q,s,f) as u128);
    let slip = word() as u16;
    assert!(slip <= 1000);
    put(amounts::within(q,slip,f) as u128);
    let (held,share,num,den) = (word(),word() as u16,read(),read());
    assert!(share <= 10000 && num > 0 && den > 0);
    assert!(num <= 4722366482869645213696 && den <= 4722366482869645213696);
    assert!(num <= den * 1000000000000 && den <= num * 1000000000000);
    put(amounts::sale(held,share) as u128);
    put(amounts::scale(held,num,den));
    put(amounts::scale(held,den,num));
    let (reserve,base) = (word(),word());
    assert!(base > 0 && reserve as u128 <= base as u128 * 1000000000000);
    put(amounts::scale(held,reserve as u128,base as u128));
    let (w,p,u) = (read(),word(),word());
    assert!(w < 100000000000000000000 && p < u && u <= 1000000000000000000);
    let raw = amounts::parse(w,p,u);
    put(raw);
    let (whole,part) = amounts::format(raw,u);
    put(whole);
    put(part as u128);
    put(amounts::trade(raw,flag()) as u128);
    let cut = word();
    assert!(cut > 0);
    put(amounts::display(raw,cut,flag()));
    let (whole,frac) = (read(),word());
    assert!(frac < 1000000000);
    put(amounts::lamports(whole,frac) as u128);
}

fn recurring() {
    put(schedule::terms(word() as u8,flag(),word() as u8,read(),word() as u32) as u128);
    let (count,k,i,j) = (word() as u8,word() as u8,word() as u8,word() as u8);
    let (each,bps,rung) = (read(),word() as u8,read());
    assert!(i < k && k <= 5 && count >= 2*k && count <= 30 && bps <= 100);
    assert!(each < 100000000000000000000 && rung < 100000000000000000000);
    put(schedule::rounds(count,k,i) as u128);
    let (amt,fee,need) = schedule::leg(each,bps,count,k,i);
    put(amt);
    put(fee);
    put(need);
    put(schedule::cap(rung,k));
    let (start,every) = (word(),word() as u32);
    let (offset,interval,time) = schedule::timing(start,every,k,i,j);
    put(offset as u128);
    put(interval as u128);
    put(time);
    let (deadline,begin) = schedule::deadline(start,every,i,word());
    put(deadline);
    put(begin);
    put(schedule::fits(each,bps,count,k,word()) as u128);
}

fn main() {
    for _ in 0..word() {
        pricing();
        locks();
        orders();
        values();
        recurring();
    }
    io::stdout().flush().unwrap();
}
