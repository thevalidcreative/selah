<script setup lang="ts">
/** The front door: search first, then what people come here to do. */
function openSearch() {
  document.querySelector<HTMLButtonElement>(".VPNavBarSearch button")?.click();
}

const tasks = [
  {
    title: "Get ready",
    links: [
      ["Install Selah", "/getting-started/install"],
      ["Set up in three choices", "/getting-started/first-setup"],
      ["Run your first service", "/getting-started/first-service"],
      ["Plan a service", "/guides/plan-a-service"],
    ],
  },
  {
    title: "Songs, verses and media",
    links: [
      ["Bring in song files", "/guides/import-songs"],
      ["Show Bible verses", "/guides/show-verses"],
      ["Let Selah listen for verses", "/guides/listening"],
      ["PowerPoint and PDF slides", "/guides/powerpoint-pdf"],
    ],
  },
  {
    title: "Screens and devices",
    links: [
      ["Choose how the screen looks", "/guides/look-and-themes"],
      ["Use more than one screen", "/guides/several-screens"],
      ["Phones and tablets", "/guides/phones-and-tablets"],
      ["OBS, vMix and streaming", "/guides/obs-vmix"],
    ],
  },
  {
    title: "Look after it",
    links: [
      ["Every setting explained", "/settings/"],
      ["Share with other computers", "/guides/several-computers"],
      ["Back up and restore", "/guides/backup"],
      ["Train volunteers", "/best-practices/volunteers"],
    ],
  },
];

const fixes = [
  [
    "Nothing shows on the projector",
    "/troubleshooting/screen#nothing-shows-on-the-projector",
  ],
  [
    "Selah does not hear the microphone",
    "/troubleshooting/listening#no-sound-is-coming-from-the-microphone",
  ],
  ["A phone cannot open the remote control", "/troubleshooting/devices#a-phone-cannot-open-the-page"],
  ["A video will not play", "/troubleshooting/media-and-slides#a-video-will-not-play"],
  ["The Mac says Selah is damaged", "/troubleshooting/install#mac-says-selah-is-damaged"],
];
</script>

<template>
  <div class="home">
    <section class="intro">
      <div class="words">
        <h1>Help for running your service with Selah</h1>
        <p>
          Selah is a free app for Windows, Mac and Linux that puts songs, Bible
          verses, pictures and video on the screen at church. It works without
          the internet, and it can listen for Bible verses as they are spoken.
        </p>
        <button class="ask" type="button" @click="openSearch">
          <svg viewBox="0 0 24 24" aria-hidden="true">
            <circle cx="11" cy="11" r="7" />
            <path d="m20 20-4-4" />
          </svg>
          Search the help
        </button>
        <p class="ways">
          <a class="main" href="/getting-started/install">Install Selah</a>
          <a href="/getting-started/what-is-selah">What Selah does</a>
        </p>
      </div>
      <a class="picture" href="/guides/run-live" aria-label="How to run a service live">
        <img
          src="/screens/live.webp"
          width="1800"
          height="1106"
          alt="The Live page in Selah: the order of service on the left, slides in the middle, and the screen, Next button and a suggested verse on the right"
        />
      </a>
    </section>

    <section aria-labelledby="tasks">
      <h2 id="tasks">What would you like to do?</h2>
      <div class="tasks">
        <div v-for="task in tasks" :key="task.title">
          <h3>{{ task.title }}</h3>
          <ul>
            <li v-for="[text, link] in task.links" :key="link">
              <a :href="link">{{ text }}</a>
            </li>
          </ul>
        </div>
      </div>
    </section>

    <section class="wrong" aria-labelledby="wrong">
      <div>
        <h2 id="wrong">Something not working?</h2>
        <p>
          Start with the closest match, or see
          <a href="/troubleshooting/">all troubleshooting</a>,
          <a href="/known-issues">known issues</a> and
          <a href="/faq">common questions</a>.
        </p>
      </div>
      <ul>
        <li v-for="[text, link] in fixes" :key="link">
          <a :href="link">{{ text }}</a>
        </li>
      </ul>
    </section>
  </div>
</template>

<style scoped>
.home {
  max-width: 1280px;
  margin: 0 auto;
  padding: 56px 32px 96px;
}
.intro {
  display: grid;
  grid-template-columns: minmax(0, 5fr) minmax(0, 7fr);
  gap: 56px;
  align-items: center;
}
h1 {
  font-size: clamp(2.1rem, 4vw, 3.15rem);
  line-height: 1.08;
  font-weight: 700;
  letter-spacing: -0.025em;
  text-wrap: balance;
}
.words > p {
  margin-top: 20px;
  max-width: 34rem;
  color: var(--vp-c-text-2);
  font-size: 1.1rem;
  line-height: 1.6;
}
.ask {
  display: flex;
  align-items: center;
  gap: 12px;
  width: 100%;
  max-width: 34rem;
  margin-top: 28px;
  padding: 14px 16px;
  border: 1px solid var(--vp-c-border);
  border-radius: 8px;
  background: var(--vp-c-bg-elv);
  color: var(--vp-c-text-2);
  font-size: 1.05rem;
  text-align: left;
  transition: border-color 0.15s;
}
.ask:hover {
  border-color: var(--vp-c-brand-1);
}
.ask svg {
  width: 20px;
  height: 20px;
  fill: none;
  stroke: var(--vp-c-brand-1);
  stroke-width: 2;
  stroke-linecap: round;
}
.words > .ways {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 12px 24px;
}
.ways a {
  color: var(--vp-c-brand-1);
  font-size: 1rem;
  font-weight: 500;
}
.ways a:hover {
  text-decoration: underline;
}
.ways .main {
  padding: 11px 20px;
  border-radius: 8px;
  background: #c9a24b;
  color: #141b2e;
  font-weight: 700;
}
.ways .main:hover {
  background: #d8b563;
  text-decoration: none;
}
.picture img {
  width: 100%;
  height: auto;
  border: 1px solid var(--vp-c-divider);
  border-radius: 10px;
}
section + section {
  margin-top: 88px;
}
h2 {
  font-size: 1.75rem;
  line-height: 1.2;
  font-weight: 700;
  letter-spacing: -0.015em;
}
.tasks {
  display: grid;
  grid-template-columns: repeat(4, minmax(0, 1fr));
  gap: 40px;
  margin-top: 28px;
}
h3 {
  font-size: 1.05rem;
  font-weight: 700;
}
li a {
  display: block;
  padding: 9px 0;
  color: var(--vp-c-text-2);
  line-height: 1.4;
}
.tasks ul {
  margin-top: 6px;
}
li a:hover {
  color: var(--vp-c-brand-1);
}
.wrong {
  display: grid;
  grid-template-columns: minmax(0, 5fr) minmax(0, 7fr);
  gap: 56px;
  padding-top: 48px;
  border-top: 1px solid var(--vp-c-divider);
}
.wrong p {
  margin-top: 12px;
  color: var(--vp-c-text-2);
  line-height: 1.6;
}
.wrong p a {
  color: var(--vp-c-brand-1);
  text-decoration: underline;
  text-underline-offset: 3px;
}
.wrong li + li {
  border-top: 1px solid var(--vp-c-divider);
}
.wrong li a {
  padding: 13px 0;
  color: var(--vp-c-text-1);
}

@media (max-width: 960px) {
  .intro,
  .wrong {
    grid-template-columns: minmax(0, 1fr);
    gap: 36px;
  }
  .tasks {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }
}
@media (max-width: 640px) {
  .home {
    padding: 32px 24px 64px;
  }
  section + section {
    margin-top: 60px;
  }
}
@media (max-width: 460px) {
  .tasks {
    grid-template-columns: minmax(0, 1fr);
    gap: 28px;
  }
}
</style>
