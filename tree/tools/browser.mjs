import {createRequire} from 'node:module'
import {homedir} from 'node:os'
import {join} from 'node:path'
const require = createRequire(import.meta.url)
export async function chromium(run) {
  const browser = await require('playwright').chromium.launch({
    executablePath: process.env.CHROME || join(homedir(),'.cache/ms-playwright/chromium-1243/chrome-linux64/chrome'),
    headless:true, args:['--enable-precise-memory-info','--js-flags=--expose-gc',
      '--disable-background-networking','--disable-component-update','--host-resolver-rules=MAP * ~NOTFOUND']
  })
  try {
    const page = await browser.newPage({offline:true})
    page.on('pageerror', e=>console.error(e.message))
    return await run(page,browser.version())
  } finally {await browser.close()}
}
