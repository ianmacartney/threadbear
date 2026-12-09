import assert from 'node:assert/strict';
import { Then, When } from '@cucumber/cucumber';
import type { Dump } from '../support/driver.ts';
import type { ThreadbearWorld } from '../support/world.ts';

// The sidebar's Review requests as the dump gives them (`reviewRequests`,
// desktop/gpui/src/review_requests.rs `review_requests_dump`).
const requests = (d: Dump) => d.sidebar.reviewRequests?.rows ?? [];
const request = (d: Dump, title: string) => requests(d).find((r) => r.title === title);

Then('the review requests list {string} then {string}', async function (this: ThreadbearWorld, first: string, second: string) {
  await this.until(`review requests "${first}" then "${second}"`, (d) => {
    const titles = requests(d).map((r) => r.title);
    return titles.length === 2 && titles[0] === first && titles[1] === second;
  });
});

Then('the review request {string} reads {string} and has waited {string}', async function (this: ThreadbearWorld, title: string, place: string, waited: string) {
  const r = await this.until(`the review request "${title}"`, (d) => request(d, title));
  assert.equal(r.place, place);
  assert.equal(r.waited, waited);
});

Then('the review request {string} is late', async function (this: ThreadbearWorld, title: string) {
  await this.until(`"${title}" marked late`, (d) => request(d, title)?.late === true);
});

Then('the review request {string} isn\'t late', async function (this: ThreadbearWorld, title: string) {
  await this.until(`"${title}" not marked late`, (d) => request(d, title)?.late === false);
});

// As a person would: the heading's button, whose tooltip says what it'll do.
When('I click the review requests heading', async function (this: ThreadbearWorld) {
  const d = await this.until('the review requests', (d) => (requests(d).length ? d : undefined));
  await this.app.do({ cmd: 'click', tip: `${d.sidebar.reviewRequests?.folded ? 'Show' : 'Hide'} Review requests` });
});

Then('the review requests are folded', async function (this: ThreadbearWorld) {
  await this.until('review requests folded', (d) => d.sidebar.reviewRequests?.folded === true);
});

Then('the review requests aren\'t folded', async function (this: ThreadbearWorld) {
  await this.until('review requests open', (d) => d.sidebar.reviewRequests?.folded === false);
});

// The row's tooltip starts with the PR's title.
When('I click the review request {string}', async function (this: ThreadbearWorld, title: string) {
  await this.until(`the review request "${title}"`, (d) => request(d, title));
  await this.app.do({ cmd: 'click', tipPrefix: title });
});

Then('there are no review requests', async function (this: ThreadbearWorld) {
  await this.until('the threads listed', (d) => d.sidebar.loading === false);
  const d = await this.app.dump();
  assert.deepEqual(requests(d), []);
});

// The user's own PRs with a review to act on (`reviewed` in the same dump).
const reviewed = (d: Dump) => d.sidebar.reviewRequests?.reviewed ?? [];

Then('my reviewed PRs list {string} then {string}', async function (this: ThreadbearWorld, first: string, second: string) {
  await this.until(`reviewed PRs "${first}" then "${second}"`, (d) => {
    const titles = reviewed(d).map((r) => r.title);
    return titles.length === 2 && titles[0] === first && titles[1] === second;
  });
});

Then('my reviewed PR {string} reads {string} and has waited {string}', async function (this: ThreadbearWorld, title: string, place: string, waited: string) {
  const r = await this.until(`the reviewed PR "${title}"`, (d) => reviewed(d).find((x) => x.title === title));
  assert.equal(r.place, place);
  assert.equal(r.waited, waited);
});

Then('there are no reviewed PRs of mine', async function (this: ThreadbearWorld) {
  const d = await this.app.dump();
  assert.deepEqual(reviewed(d), []);
});
