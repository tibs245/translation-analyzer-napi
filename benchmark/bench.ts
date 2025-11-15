import { Bench } from 'tinybench'

import { detailedReportForProject, defaultSettings } from '../index.js'

const b = new Bench()

b.add('Native a + 100', () => {
  console.log(detailedReportForProject(["/Users/tibs/Workspace/ovh/manager"], "/Users/tibs/Workspace/ovh/manager/packages/manager/apps/hycu", defaultSettings()).length)
})

await b.run()

console.table(b.table())
