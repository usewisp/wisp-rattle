export const median=values=>Number(values.slice().sort((a,b)=>a-b)[Math.floor(values.length/2)].toFixed(3));
export function rows({samples}) {
  const result=[];
  for(const config of new Set(samples.map(s=>s.config))) {
    for(const stage of Object.keys(samples[0].times)) {
      function get(side){
        const set=samples.filter(s=>s.config===config&&s.side===side&&s.i);
        if(set.length!==5||!set.every(s=>s.verified)) throw Error('incomplete '+config);
        return median(set.map(s=>s.times[stage]));
      }
      result.push({stage,config,today_ms:get('today'),new_ms:get('new')});
    }
  }
  return result;
}
