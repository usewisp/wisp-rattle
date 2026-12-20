import { id,platform,tiers,locks,limit,dca,quotes,rail,swap,rules,needed,plan,guards,policy } from './reference.mjs';
import { spawnSync } from 'node:child_process';
import assert from 'node:assert/strict';

const N = Number(process.argv[3] ?? 100000), B = 2048;
const U = 2n**64n, S = 2n**53n-1n, D = 10n**20n, mask = U-1n;
let state = 0x57d2b4a1;
function random(n) {
  state ^= state << 13; state ^= state >>> 17; state ^= state << 5;
  return (state >>> 0) % n;
}
const big = (bound=U) => ((BigInt(random(2**32))<<64n) + (BigInt(random(2**32))<<32n) + BigInt(random(2**32))) % bound;
const bit = () => Boolean(random(2));
const choose = a => a[random(a.length)];
const around = a => a.flatMap(x => [x-1,x,x+1]);
const edges = [0n,1n,2n,3n,4n,5n,9n,10n,99n,100n,199n,200n,201n,9999n,10000n,10001n,S-1n,S,S+1n,S+2n,mask-1n,mask];
const rates = [1,10,15,25,30,40,50], thresholds = [0,...around([250,2500,10000])];
const mints = Array.from('ABCDEFG',c=>c.repeat(32));
let i, input, expected, labels, seen = new Set();
const edge = (a,other,period=1) => i < B ? a[Math.floor(i/period)%a.length] : other;
const flag = period => edge([false,true],bit(),period);
const value = () => edge(edges,big());
const positive = () => value() || 1n;
function add(name,args,...results) {
  seen.add(name);
  input.push(...args.map(BigInt));
  for (const x of results) { expected.push(BigInt(x)); labels.push(name); }
}
function attempt(f, pattern, fallback=0) {
  try { return f(); } catch(e) { if (!pattern.test(e.message)) throw e; return fallback; }
}

function pricing() {
  const ext=edge([0n,1n,S,S+1n],big(S+2n)), fee=edge([0n,1n,S,S+1n],big(S+2n),4);
  const priorityPrice=edge([0n,1n,199999n,200000n,200001n],big(210000n),16);
  const neg=flag(80), feeNeg=flag(160), priceNeg=flag(320);
  add('withdrawal',[ext,neg,fee,feeNeg,priorityPrice,priceNeg],
    attempt(()=>policy.withdrawal({extAmount:Number(neg?-ext:ext),fee:Number(feeNeg?-fee:fee)},
      Number(priceNeg?-priorityPrice:priorityPrice)),/Invalid withdrawal plan/));
  const basis=edge([0n,1n,S,S+1n,mask],big(2n*S));
  const recipient=edge([null,platform.WISP_TREASURY_ADDRESS,platform.WISP_BUYBACK_ADDRESS],
    choose([null,null,platform.WISP_TREASURY_ADDRESS,platform.WISP_BUYBACK_ADDRESS]),5);
  add('basis',[basis,!!recipient],attempt(()=>!!platform.platformFeeInstructions(recipient??tiers.WISP_MINT,basis),/fee basis|fee recipient/));
  const prior=edge([0,1,890879,890880,Number(S),Number(S+1n)],random(900000));
  const gift=edge([0n,1n,890879n,890880n,mask],big(900000n),6);
  const minimum=edge([0,1,890880,Number(S),Number(S+1n)],1+random(2000000),30);
  add('capacity',[prior,gift,minimum],attempt(()=>{guards.assertFeeRecipientCapacity(prior,gift,minimum);return true;},/rent accounting|initialized/));
  const amount=edge([0n,S,S+1n],big(S+2n));
  const r=edge([0,3499999,3500000,3500001],1000+random(3600000),3);
  const fixed=edge([0,5999999,6000000,6000001],1000+random(6200000),12);
  add('reviewed',[amount,r,fixed],attempt(()=>quotes.withdrawalFee(String(amount),
    {withdraw_fee_rate:r/1e9,withdraw_rent_fee:fixed/1e9})>=0n,/exceed|Invalid withdrawal/));
  const use=edge([0,1,2,3,4,5,333332,333333,333334,400000,Number(S)],random(400001));
  add('compute',[use],attempt(()=>guards.sizedComputeLimit(use,guards.DIRECT_COMPUTE_UNIT_CEILING),/compute/));
  const candidate=edge([...new Set([0,...around(rates),65535])],random(55));
  const on=flag(24), historic=flag(48);
  globalThis.__WISP_FEATURE_TIERS__=on;
  add('band',[candidate,on,historic],attempt(()=> (historic?id.validHistoricFeeBps:id.validFeeBps)(candidate)>0,/Invalid fee band/));
  const amt=value(), bps=edge(rates,choose(rates),edges.length);
  globalThis.__WISP_FEATURE_TIERS__=true;
  add('charge',[amt,bps],(historic?id.platformFeeHistoric:id.platformFee)(amt,bps));
  const { treasury,buyback }=platform.feeSplit(amt);
  add('split',[],treasury,buyback);
  const base=edge([...edges.filter(x=>x>0n&&x<=S),...around([Math.ceil(40000/bps)]).map(BigInt)],1n+big(S));
  const instructions=platform.platformFeeInstructions(tiers.WISP_MINT,base,bps,{historic});
  const transfers=instructions.map(ix=>ix.data.readBigUInt64LE(4));
  assert.equal(instructions[0].keys[1].pubkey.toString(),platform.WISP_TREASURY_ADDRESS);
  if(instructions[1]) assert.equal(instructions[1].keys[1].pubkey.toString(),platform.WISP_BUYBACK_ADDRESS);
  add('transfers',[base],transfers[0],transfers[1]??0n,transfers.length);
  add('budget',[],rules.buyInputWithin(amt,bps));
  const h=edge(thresholds,random(13000)), l=edge(thresholds,random(13000),10);
  const h2=h+edge([0,1,2500,10000],random(5000),100), l2=l+edge([0,1,2500,10000],random(5000),400);
  const band=tiers.tierBand({heldUsd:h,lockedUsd:l});
  add('tier',[h,l,h2,l2],band?.bps??50);
  add('upgrade',[],tiers.tierBand({heldUsd:h2,lockedUsd:l2})?.bps??50);
  const epoch=id.FEE_PROMO.until, accepted=edge([epoch,epoch-1,epoch+1],epoch+random(10**9),10);
  const now=edge(around([epoch,accepted,accepted+2592000000]),epoch-10**9+random(2**32));
  add('choice',[now,accepted],rules.choose({customer:{referral:{acceptedAt:accepted}}},()=>now,()=>true,()=>band&&({band})).bps);

  const gross=edge([0n,1n,1999n,2000n,2001n,S],big(S+1n));
  const need=edge([1n,2n,999999n,1000000n,1000001n,S-1n,S],big(10n**13n)+1n,6);
  const rate=edge([0,1000,3499999,3500000],1000+random(3499001),42);
  const rent=edge([0,1000,5999999,6000000],1000+random(5999001),168);
  const config={withdraw_fee_rate:rate/1e9,withdraw_rent_fee:rent/1e9};
  add('provider',[gross,need,rate,rent],quotes.withdrawalFee(String(gross),config));
  const g=attempt(()=>quotes.smallestWithdrawalFor(need,config),/Invalid withdrawal amount/,0n);
  add('gross',[],g);
  const least=edge([1n,999999n,1000000n,1000001n],1n+big(10n**13n),7);
  config.minimum_withdrawal={sol:Number(least)/1e9};
  add('needed',[least],needed(need,config));
  const cap=edge([0n,g?g-1n:0n,g,g+1n,S,S+1n],choose([S,g,g?g-1n:0n]));
  const ceiling=edge([0n,g?g-need:0n,g>need?g-need-1n:0n,S],choose([S,g?g-need:0n]),6);
  const args={desiredNetLamports:String(need),noteAmounts:[String(cap)],config,maximumFeeLamports:String(ceiling),now:0};
  add('quote',[cap,ceiling],attempt(()=>quotes.withdrawalQuote(args).grossLamports,/Largest two|Unsupported provider numeric|fee ceiling/));
  const a=value(), p=edge([0n,1n,999999n,1000000n,1000001n,mask],big(),edges.length);
  add('priority',[a,p],swap.priorityLamports(a,p));
  const units=edge([1,2,400000,...around([45000000000,10**12]),Number(S)],1+random(1400000));
  const faster=flag(10), estimate=edge([0,1,999999,1000000,1000001,2999999,3000000,3000001,Number(S)],random(4000000),20);
  add('speed',[units,faster,estimate],attempt(()=>swap.speedPrice(faster?'faster':'fast',units,estimate),/too large/));
  const speed=edge([null,'fast','faster'],choose([null,'fast','faster']),90);
  const speedCap=swap.SPEED_PRESETS[speed]?.capLamports??0;
  const balance=edge([0n,5250000n,6250000n,6255000n,S],big(10n**10n));
  const rentCost=edge([0,2039280],random(5000000),5);
  const extra=edge([0n,1n,2500000n],big(5000000n),10);
  const max=edge([999999n,1000000n,1000001n,mask],bit()?mask:big(10n**10n),30);
  add('sized',[balance,rentCost,speedCap,extra,max],attempt(()=>plan.sized(balance,rentCost,speed,extra,max,bps),/too small/));
  const side=flag(2)?'buy':'sell', output=positive(), preset=swap.SPEED_PRESETS[speed];
  const price=edge([244999,245000,245001],random(3000001),3);
  const priority=preset?swap.priorityLamports(1000000,price):0n;
  add('debit',[side==='buy',base,output,preset?.tipLamports??0,priority],
    plan.direct(id.platformFee,side,base,output,bps,rentCost,preset,1000000,price));
  add('routed',[],...plan.routed(id.platformFee,side,base,output,bps,balance,rentCost,Number(extra)));
}

function vesting() {
  const created=edge([0,1000000000],1000000000+random(10**8),500);
  const start=created?created+edge(around([-3600,0]),random(8000)-4000,60):0;
  const cliff=created+edge(around([7776000]),random(16000000),20);
  const freq=edge([0,1,60],random(3600),4), periods=edge([0,1,5],random(100),12);
  const now=edge([cliff-1,cliff,cliff+freq,cliff+freq*periods],cliff-10000+random(200000));
  const initial=value(),step=value(),claimed=edge([0n,mask],big(),40),balance=edge([0n,1n,mask],big(),120);
  const e={cliffTime:BigInt(cliff),frequency:BigInt(freq),numberOfPeriod:BigInt(periods),cliffUnlockAmount:initial,
    amountPerPeriod:step,totalClaimedAmount:claimed,vestingStartTime:BigInt(start),mint:'m',recipient:'r',
    cancelMode:0,updateRecipientMode:0,cancelledAt:0n,tokenProgramFlag:0};
  add('change',[cliff,freq,periods,initial,step,now],locks.escrowNextChange(e,now)??0);
  add('vest',[],locks.escrowTotal(e),locks.escrowUnlocked(e,now));
  add('locked',[claimed,balance],locks.escrowLocked(e,now,balance));
  add('eligible',[start,created],locks.checkEscrow(e,{mint:'m',recipients:['r'],createdAt:created,now,escrowBalance:balance}).ok);
}

function orders() {
  const hasTp=flag(1),hasSl=flag(2),hasNet=flag(4);
  const gain=edge(around([500,1000000]),random(1000001),8);
  const loss=edge(around([500,9500]),random(10000),48);
  const sol=edge(around([10000000,10**15]),Number(big(10n**15n)),288);
  const portion=edge([2500,5000,7500,10000,0,2499,10001],choose([2500,5000,7500,10000,random(10001)]),32);
  const slippage=edge(around([100,1000]),random(1100),64);
  add('valid',[hasTp,gain,hasSl,loss,hasNet,sol,portion,slippage],
    attempt(()=>policy.valid(hasTp?gain:null,hasSl?loss:null,hasNet?String(sol):null,portion,slippage),/Set |Take-profit|Stop-loss|The take-profit|Exit slippage/));
  const tp=edge([500,501,1000000],500+random(999501),10);
  const sl=edge([500,501,9500],500+random(9001),30);
  const v=edge([0n,1n,...around([10000+tp,10000-sl]).map(BigInt),mask],big());
  const n=edge([1n,0n,mask],big(),90), l=edge([10000n,0n,mask],big(),270), t=edge([1n,mask],positive(),810);
  const o={ref:{lamports:l,tokens:t},tp:{bps:tp},sl:{bps:sl}};
  const product=rules.product(l,n,o);
  add('wide',[v,n,l,t,tp,sl],product>>64n,product&mask);
  add('exits',[],rules.exitHit(o,'tp',v,n),rules.exitHit(o,'sl',v,n));
  const share=choose([2500,5000,7500,10000]), target=edge([1n,10000000n,10n**15n],10000000n+big(10n**15n));
  o.tp={net:{lamports:target},shareBps:share};
  add('net_hint',[share,target],rules.exitHit(o,'tp',v,n));
  const routed=flag(3), venue=edge(around([2500000]),random(3000000));
  const summary={quotedOutput:v,inputAmount:n,minimumOutput:big(),platformFeeLamports:big(10n**10n),intermediateRentLamports:random(10**7),
    venueAccountRentLamports:venue,venue:routed?'routed':'curve',speed:{tipLamports:random(10**6),priorityLamports:random(10**6)}};
  const cost=summary.minimumOutput-rules.exitGuaranteedNet(summary);
  summary.minimumOutput=edge([0n,cost+target-1n,cost+target,cost+target+1n,mask],bit()?big(10n**15n):big());
  add('net',[summary.minimumOutput,summary.platformFeeLamports,summary.intermediateRentLamports,venue,routed,
    summary.speed.tipLamports,summary.speed.priorityLamports,target],summary.minimumOutput-rules.exitGuaranteedNet(summary),rules.confirm(o,summary)[0]);
  add('pick',[],[null,'sl','tp'].indexOf(rules.confirm(o,summary)[1]));
  const below=flag(5), dir=below?'below':'above', L=positive(), T=edge([1n,2n,mask],positive(),22);
  const a=edge([0n,1n,L,L,L],big()), b=edge([T,0n,T-1n,T,T+1n>mask?T:T+1n],big());
  const ratio={lamports:String(L),tokens:String(T)};
  add('divisor',[below,L,T,a,b],rules.gcd(L,T));
  add('hit',[],limit.limitHit(dir,ratio,a,b));
  const slip=edge([100,101,999,1000],100+random(901),10);
  const cap=limit.limitCap(dir,ratio,slip);
  add('triggers.cap',[slip],cap.lamports,cap.tokens);
  const buy=edge([1n,2n,3n,4n,10n**19n-1n],1n+big(10n**19n-1n),22);
  const floor=BigInt(limit.limitFloor(buy,ratio));
  add('floor',[buy],floor);
  const move=edge([-9500,-100,100,100000],bit()?-100-random(9401):100+random(99901));
  const moved=plan.moved({inputAmount:buy,quotedOutput:T},move);
  add('moved',[10000+move],moved.lamports,moved.tokens);
  const budget=bit()?buy:buy+1n, submitted=bit()?floor:floor+1n;
  const min=edge([floor-1n,floor,floor+1n],choose([floor-1n,floor,floor+1n,big()]));
  add('approved',[buy,budget,submitted,floor,min],rules.approved({input:String(budget)},
    {inputAmount:String(buy),outputFloor:String(submitted),minimumOutput:String(min)},String(floor)));
  const c=positive(), micros=positive(), supply=positive();
  const r=limit.marketCapTrigger({capCents:c,solUsdMicros:micros,supply});
  add('market',[c,micros,supply],r.lamports,r.tokens);
  const p=edge([1,1000000,4294967295],1+random(4294967295),22);
  const s=edge([1n,5000000n,4294967295n,4294967296n,10n**15n,S,S+1n,mask],positive(),66);
  add('cents',[p,s],limit.marketCapCents(ratio,{solUsdMicros:p,supply:s}));
}

const normalized = text => text.replaceAll(',','').split('.');
function values() {
  const isSol=flag(1), length=edge([0,1,19,20,21,22],random(23),2);
  const dec=isSol?9:edge([0,1,9,17,18,19],random(20),12);
  const dot=flag(72), placesIn=dot?edge([0,1,dec,dec+1,Math.max(dec-1,0)],random(21),144):0;
  const positive=(length+placesIn)>0 && flag(720);
  const specDigits=('0'.repeat(length+placesIn)+(positive?'1':'0')).slice(1);
  const test=specDigits.slice(0,length)+(dot?'.':'')+specDigits.slice(length);
  add('precision',[isSol,length,dot,placesIn,dec,positive],
    attempt(()=>Boolean(isSol?id.lamports(test):swap.tokenUnits(test,dec)),/Enter SOL|trade amount|outside supported/));
  const q=value(), slip=edge([0,1,99,100,999,1000,1001],random(1002),22);
  const f=edge([0n,1n,q||1n,q+1n,10n**30n-1n],choose([0n,q,big(),big()]),154);
  const limit=f||null;
  add('minimum',[q,slip,f],attempt(()=>swap.minimumOutput(q,slip),/Unsupported output|rounds to zero/));
  add('limited',[],attempt(()=>swap.limitedOutput(q,slip,limit),/Unsupported output|rounds to zero|above your limit/));
  const validSlip=Math.min(slip,1000);
  add('within',[validSlip],attempt(()=>swap.slippageWithin(q,validSlip,limit),/above your limit/,1001));
  const held=value(), share=edge([1,2500,5000,7500,9999,10000],1+random(10000),22);
  const multiplier=edge([1,0.5,0.001,1.1,1.5,1e12,1e-6,1.00000001e-6],(1+random(10000000))/(bit()?10000:1000000),22);
  const {num,den}=swap.multiplierFraction(multiplier);
  assert(num<=2n**72n && den<=2n**72n);
  add('sale',[held,share,num,den],attempt(()=>rules.sale(held,share),/less than one unit/));
  add('scale',[],swap.rawToScaled(held,multiplier),swap.scaledToRaw(held,multiplier));
  const reserve=1n+big(10n**12n), base=1n+big(mask);
  add('scale',[reserve,base],policy.hint(held,reserve,base));
  const decimals=edge(Array.from({length:19},(_,j)=>j),random(19),22), u=10n**BigInt(decimals);
  const w=edge([0n,1n,S,S+1n,mask,U,D-1n],bit()?big(D):big(10n**6n)), part=edge([0n,u-1n],big(u),7);
  const text=String(w)+(decimals?'.'+String(part).padStart(decimals,'0'):'');
  const raw=BigInt(attempt(()=>swap.tokenUnits(text,decimals),/Invalid trade amount/));
  assert.equal(BigInt(rail.textToUnits(text,decimals)??0),raw);
  add('parse',[w,part,u],raw);
  const [whole,frac='']=normalized(rules.exactUnits(raw,decimals));
  add('format',[],whole,frac.padEnd(decimals,'0'));
  const sol=flag(418);
  add('trade',[sol],attempt(()=>swap.tradeAmount(String(raw),{sol})>0n,/trade amount/));
  const places=edge([0,6,decimals],random(decimals+1),418), shown=Math.min(decimals,places), up=bit();
  const [displayed,digits='']=normalized(rail.unitsText(raw,decimals,places,{roundUp:up}));
  add('display',[10n**BigInt(decimals-shown),up],displayed+digits.padEnd(shown,'0'));
  const integer=edge([0n,1n,9007199n,9007200n,D-1n],big(10000000n),7);
  const decimal=edge([0n,1n,254740990n,254740991n,254740992n,999999999n],big(1000000000n));
  const typed=(integer===0n&&bit()?'':String(integer))+(bit()?',':'.')+String(decimal).padStart(9,'0');
  const rawSol=attempt(()=>id.lamports(typed),/outside supported range/);
  if(rawSol) assert.equal(id.lamports(id.sol(rawSol)),rawSol);
  add('lamports',[integer,decimal],rawSol);
}

function recurring() {
  const intervals=dca.RECURRING.everyMs;
  const k=edge([1,2,3,4,5],1+random(5)), count=edge([2*k,2*k+1,29,30],2*k+random(31-2*k),5);
  const index=edge([0,k-1],random(k),20), each=edge([10000000n,10000001n,S,S+1n,mask,D-1n],10000000n+big(bit()?D-10000000n:10n**10n),40);
  const every=edge(intervals,choose(intervals),240);
  const num=edge([0,1,2,3,4,5,6],random(7)), basket=flag(7), buys=edge([1,2,2*num-1,2*num,30,31].map(x=>Math.max(0,x)),random(32),14);
  const amount=edge([9999999n,10000000n,D-1n,D],choose([each,each,each,9999999n]),84);
  const ms=edge([...intervals,3600001],choose(intervals),336);
  add('terms',[num,basket,buys,amount,ms],attempt(()=>Boolean(dca.recurringTerms({mode:basket?'basket':'one',
    mints:mints.slice(0,num),count:buys,inputLamports:String(amount),everyMs:ms})),/Choose|basket|Each buy/));
  const terms={mints:mints.slice(0,k),count,inputLamports:String(each),everyMs:every,
    feeBps:edge([0,1,50,100],random(101),10),rung:String(edge([1n,S,D-1n],1n+big(D-1n)))};
  const legs=dca.legsOf(terms), leg=legs[index], j=edge([0,leg.rounds-1],random(leg.rounds),40);
  add('rounds',[count,k,index,j,each,terms.feeBps,terms.rung],leg.rounds);
  add('leg',[],leg.inputTotal,leg.wispFee,dca.legNeeds(leg));
  add('schedule.cap',[],dca.recurringCap(terms));
  const start=edge([0,Number(S)-30*every],Number(big(10n**13n)),20);
  add('timing',[start,every],leg.offsetMs,leg.intervalMs,dca.buyTimes(start,terms)[index+j*k]);
  const now=edge(around([start+leg.offsetMs-60000]).map(x=>Math.max(0,x)),start+random(2**30));
  const [deadline,begin]=plan.timing({createdAt:start,terms},index,()=>now,dca.legsOf);
  add('deadline',[now],deadline,begin??0);
  const required=dca.legNeeds(legs[0]);
  const net=required>mask?mask:choose([required,required-1n,required+1n,big()]);
  add('fits',[net],attempt(()=>plan.fits(legs,dca.legNeeds,net),/cannot hold/));
}

function pack(arr) {
  const buf=Buffer.allocUnsafe(16*arr.length);
  arr.forEach((x,j)=>{buf.writeBigUInt64LE(x&mask,16*j);buf.writeBigUInt64LE(x>>64n,16*j+8);});
  return buf;
}
for(let base=0;base<N+B;base+=1024) {
  const size=Math.min(N+B-base,1024);
  input=[BigInt(size)]; expected=[]; labels=[];
  for(i=base;i<base+size;i++) { pricing(); vesting(); orders(); values(); recurring(); }
  const run=spawnSync('bazel-bin/moneycheck/moneycheck',[],{input:pack(input),maxBuffer:16*1024*1024});
  if(run.error) throw run.error;
  assert.equal(run.status,0,run.stderr.toString()+' '+run.signal);
  const bytes=pack(expected);
  assert.equal(run.stdout.length,bytes.length);
  if(!run.stdout.equals(bytes)) {
    const j=expected.findIndex((_,j)=>!bytes.subarray(16*j,16*j+16).equals(run.stdout.subarray(16*j,16*j+16)));
    const got=run.stdout.readBigUInt64LE(16*j)+(run.stdout.readBigUInt64LE(16*j+8)<<64n);
    assert.equal(got,expected[j],labels[j]+' case '+(base+Math.floor(j*size/expected.length))+' got '+got+' expected '+expected[j]);
  }
}
assert.equal(seen.size,58);
console.log(process.version,'seed 0x57d2b4a1');
console.log(seen.size,'functions matched on',N,'random rows plus',B,'boundary rows each');
console.log([...seen].join(' '));
