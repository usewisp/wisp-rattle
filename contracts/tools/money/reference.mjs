// Import the installed sources. Slice private closures and exclude identity's
// key/wallet imports and live-dex's signing imports. No local fee formula.
import { readFileSync } from 'node:fs';
import { registerHooks } from 'node:module';
import { resolve } from 'node:path';
import { pathToFileURL } from 'node:url';

const source = name => pathToFileURL(resolve(process.argv[2], 'src', name + '.mjs')).href;
const load = name => import(source(name));
const lines = name => {
  const file = readFileSync(new URL(source(name)), 'utf8').split('\n');
  return (first, last = first) => file.slice(first - 1,last).join('\n');
};
const identity = lines('identity'), dex = lines('live-dex'), controller = lines('customer-controller');
const hook = registerHooks({load(url,ctx,next) {
  if (url === source('identity')) return {format:'module', shortCircuit:true,
    source: identity(7) + '\n' + identity(93,123)};
  return next(url,ctx);
}});
export const id = await load('identity'), platform = await load('platform-fees');
hook.deregister();
export const tiers = await load('tiers'), locks = await load('tier-checks'), limit = await load('limit-orders');
Object.assign(globalThis, {__WISP_FEATURE_EVM_HOOD__:false,__WISP_FEATURE_EVM_ELYS__:false,__WISP_FEATURE_PERPS__:false});
export const dca = await load('recurring-orders'), quotes = await load('quotes'), rail = await load('rail');
const extraction = source => import('data:text/javascript;base64,' + Buffer.from(source).toString('base64'));
export const swap = await extraction([dex(21),dex(42,56),dex(84,99),dex(102,112),dex(120,149),
  lines('live-route')(82,91)].join('\n'));
const decision = controller(1208).trim().match(/^if \((.*)\) \{ dropProposal/)[1];
const product = controller(823).split(' >= ')[1].split(';')[0];
export const rules = await extraction([
  controller(78),controller(272),controller(533),controller(776,784),controller(818,825),
  dex(21),identity(112,116),lines('limit-orders')(58),lines('app-main')(3082,3086),
  'export { exitGuaranteedNet, exitHit, gcd, exactUnits };',
  'export function choose(state, clock, tiersOn, tierBandNow) {',controller(654,661),'return feeChoice(); }',
  'export function confirm(o, summary) {',controller(934,935),'return [tpOf(summary),legOf(summary)]; }',
  'export function sale(held, shareBps) { const amount=null;',controller(3549,3553),'return tokens; }',
  'export const approved = (o, plan, floor) => !(' + decision + ');',
  'export const product = (L,n,o) => ' + product + ';'
].join('\n'));

// Only the choice of net, before the gross-up can reject an unsafe result.
export const { needed } = await extraction([
  lines('quotes')(23,27),
  'export function needed(owedLamports, config) {', lines('quotes')(32),'return need; }'
].join('\n'));

const begin = controller(1491).split('beginFillAt: ')[1].split(' }')[0];
export const plan = await extraction([
  controller(243),controller(272),controller(983),dex(21),dex(42,46),
  'export function sized(balance,rent,speed,extra,cap,bps) {',controller(2932,2936),
  'if(extra===0n) return spendable;',controller(2942,2943),'return reduced; }',
  'export function direct(platformFee,side,input,output,feeBps,rentAllowance,preset,computeUnitLimit,speedPriceMicroLamports) {',
  dex(337),dex(372,373),'return maximumDebit; }',
  'export function routed(platformFee,side,input,output,feeBps,walletBalance,positionRent,intermediateRent) {',
  dex(433),dex(452,459),'return [maximumDebit,'+dex(462).split('walletFloorLamports: ')[1].split('.toString()')[0]+']; }',
  'export function moved(quote,move) { let trigger=null;',controller(3687),'return trigger; }',
  'export function timing(o,n,clock,legsOf) { const plan=legsOf(o.terms)[n];',
  controller(1257),controller(1489),'return [legDeadline(o,n),'+begin+']; }',
  'export function fits(legs,legNeeds,net) {',controller(1666),'return true; }'
].join('\n'));
export const guards = await extraction([dex(24,31),dex(82),dex(160,164)].join('\n'));

export const policy = await extraction([
  controller(766,771),
  'export function valid(tp,sl,net,share,slip) {',controller(5381,5388),'return true; }',
  'export function withdrawal(payload,priorityMicroLamports) { if (false',
  lines('withdrawal-plan')(31,33), 'return true; }',
  'export function hint(amount,vSol,vTok) { let lamports=null;',lines('position-value')(79),'return lamports; }'
].join('\n'));
