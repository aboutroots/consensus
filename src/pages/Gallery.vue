<script setup lang="ts">
import { ref } from "vue";
import { useRouter } from "vue-router";
import BottomStatusBar from "@/components/BottomStatusBar.vue";
import FilterTabs from "@/components/FilterTabs.vue";
import PhotoGrid from "@/components/PhotoGrid.vue";
import ProgressBar from "@/components/ProgressBar.vue";
import StatsSummary from "@/components/StatsSummary.vue";
import ZoomToggle from "@/components/ZoomToggle.vue";

const router = useRouter();
const zoom = ref<"sm" | "md" | "lg">("md");
const activeFilter = ref("All");

function openFullPreview() {
  router.push("/preview");
}

const stats = {
  reviewed: 342,
  total: 1000,
  chips: [
    { label: "chosen", count: 84, textClass: "text-primary", dotClass: "bg-primary-container" },
    { label: "passed", count: 218, textClass: "text-secondary", dotClass: "bg-secondary/70" },
    { label: "undecided", count: 40, textClass: "text-on-surface-variant", dotClass: "bg-outline" },
  ],
};

const progressSegments = [
  { percent: 8.4, colorClass: "bg-primary-container" },
  { percent: 21.8, colorClass: "bg-secondary/70" },
  { percent: 4, colorClass: "bg-outline/50" },
  { percent: 65.8, colorClass: "bg-track" },
];

const filterTabs = [
  { label: "All", count: 1000 },
  { label: "Chosen", count: 84, countClass: "text-primary-container font-medium ml-1" },
  { label: "Passed", count: 218, countClass: "text-secondary ml-1" },
  { label: "Undecided", count: 40, countClass: "text-outline font-light ml-1" },
];

const photos: {
  src: string;
  alt: string;
  filename: string;
  index: string;
  status: "kept" | "passed" | "undecided";
}[] = [
  { index: "01", filename: "IMG_0412.CR3", status: "kept", alt: "High quality nocturnal photograph of intense emerald green aurora borealis swirling above snow-dusted spruce pines in Finnish Lapland under clear starry Arctic sky, crisp RAW capture", src: "https://lh3.googleusercontent.com/aida-public/AB6AXuDpzdfXKbhq1I53rRDzJeJC_WEZBOwcf8XVu6qoMf714WlTFni-vgVRuunZ51-U_PT5Hx7ei9t190PXzep68lv1WnP3G6iXTrp2LKw3GD4pG2SZpVN3r6Py-MrBorQIJoB-wjUwVfEal3rvuYykO608_n-xoIpNt-VRVjoIVBvGp57INETz1OJC1lwbjs-GA_ASi3IY7cU819ojEEPAxbnKpo29XBBlkqTyflU6IkLpI7_aUtZFA1sE" },
  { index: "02", filename: "IMG_0418.CR3", status: "kept", alt: "Stunning architectural exterior of a minimalist wooden cabin with floor-to-ceiling glass in snowbound Finnish forest with glowing amber interior lighting, captured in dusk", src: "https://lh3.googleusercontent.com/aida-public/AB6AXuCchOAWNk2j3RUtba0gA08mOrcXSJdkib_m6cgR8JP5jFlYSPtNNiAeokccir-F-SWQumH-Jg0-OPo4es_6QvMbE27w83xPPjEFfNK_nlwSt8vfdeL2KiDdCw_L23vZp20Prqx9VllLQaCHgXGJmbSNiBJOI1u-NIOtm3lPKdP4RBJGemTxjx4tE8LlIFj1wHhg7tS5WwgGmC443lKt8I38pLpl4jXrChJc52Wf1aGeCh6AvKFOJYf5" },
  { index: "03", filename: "IMG_0419.CR3", status: "passed", alt: "Motion-blurred handheld landscape of frozen Finnish lake during heavy snow squall with muted low light, soft focus camera shake", src: "https://lh3.googleusercontent.com/aida-public/AB6AXuAEnCm0IHYz6VKGqO-oMafgD-e0nUEfhr4BVqJOhnZegyHbV0jRe97eSAQmLcbQ7E8UKAgPtC3w04aTLlsoEM4iioR6qacM1yN3Aqoh_vbJN0sfe-VlH1OJOty9ukGRMgJFSZepZiLP0D1_JO_5xuFg5ry2SPBLK9nAFAvMb8D6JqYJfOlkCVabG-bGJADjMxyc19ZQnjBb_u2CQ911vLGKCDoR-SbKv1k9aWkiCgkrazizfXIRBD4m", },
  { index: "04", filename: "IMG_0420.CR3", status: "undecided", alt: "Pristine aerial vista over ice patterns on Lake Saimaa Finland with morning mist rising between small granite islands and pine islets", src: "https://lh3.googleusercontent.com/aida-public/AB6AXuCNRq0-8tWbqct0qmMhgbRab792eHO6leIJggpGyA8wBAtAjt3O85QoS_9rhSMZsnRAfJveFdMkAmqH9OROEu4S5gwKiRJbM8KeFjCeerTER1wpEFRpBveaLgr7xKGR5ujmAlNdKskqUFma4oArOFmpc2z04X-D95trNBJoOQ_MtNQBJ1ihnel8wvJNz57fu1Qbz7dt4YTdEpnVa93FRz1iBNzs1QXgPCHHp92dOxa7nPjdjTfRPw4b" },
  { index: "05", filename: "IMG_0421.CR3", status: "kept", alt: "Close-up environmental portrait of a wild Finnish reindeer with frost coating its antlers against a soft blue twilight snow horizon in Rovaniemi", src: "https://lh3.googleusercontent.com/aida-public/AB6AXuDCEn8GDg8aLLJcJfq1X2TQ-EXozL8mbJECxY7dgicstQob6vJwKm0hhL1YOqYiGwpk3cR1YXpbTyyjP4jGNNtOwyMZ92afF_1KFX7ZzodEZ5onreDYbPs3vjL00uMXvVJn-jbIbITX44IzXsGgYLsPDJl_Lhlr4kTQDTPFahlinYntx8JzbrP0W6Da3q3oc-7xu1q20uvJvdnPSHD1RXxeN8_cfHvfSpd66cCbHk6Zc006z35TUAB0" },
  { index: "06", filename: "IMG_0422.CR3", status: "undecided", alt: "Atmospheric wooden smoke sauna chimney billowing steam into sub-zero winter dusk near a hole cut into frozen lake ice in Jyvaskyla Finland", src: "https://lh3.googleusercontent.com/aida-public/AB6AXuCRaZgegc_LO1HgsR-4w-9nLYjyYwArm9KCCoc0e78IjMHiOVCmYH0r9AJHCikrxXvZ0jwrC3fZg8zZ5tX1wILStdUnmtqKu3D8BWda5jpL-R3sn3mp30-5xnHPULJ6l_8dIFaG1u3Z5UAymEGgz5y5VIeyoqvCkXz5a7aKJTMEuYtitWpHrdK_bkn4LlJYxHMmqV1i9JDbNM-nM2BmMQyW3tuSIv02TMphkAM_z7S42f-QbffLxrvH" },
  { index: "07", filename: "IMG_0423.CR3", status: "passed", alt: "Overexposed glaring white snow tundra with blown-out highlights and heavy lens flare obstructing trees in northern Oulu Finland", src: "https://lh3.googleusercontent.com/aida-public/AB6AXuDJ6cv4ixgOEFDG1q2zepCoUfr-4q0HpYV_gFKp_KbUCfiOv0bH1iJS_-ALBGJRbwQxTbAT17kl80v9HtFcbsP-KFTjRaQjylyiO9eef8G_ihpYfpW5dZtY2X-_ase3uT4IYcSFnJw-etWZ-PNh0e0ScAjT_hGOBIBDyc0Ix09q0HV-MPTre4ZQNcoa98McD-jpxAgjbtjXHQtRs7bmsYYLLaENcpshktR61Bebt7ul6ZOuYt5ZtDu2" },
  { index: "08", filename: "IMG_0424.CR3", status: "undecided", alt: "Geometric wood and glass sweeping curve facade of Oodi Central Library in Helsinki Finland under overcast silver Nordic sky", src: "https://lh3.googleusercontent.com/aida-public/AB6AXuDa5BSFmKroM52U5CKbynj5tSqEB9DLQICZiZRMfhXKCs44SxoswKTziMJqEnsUvvm0yu0ckCBwqtrZ7BvQGw8SFoUN-uxHfp9KRhEQ9e6R6BaSTDUaLY-V4DL2BCxE7aK55e81Y4Y_QZGJo0ilNLHNPTE8xI7Y0hE0Enkbj8GihoKQh2qmP2Rra4PKqYZ1Plc1_wVKGu24RtDod-95NkJlUupCkjfgpcI2ixiMY8z5vUJLBjvZASmJ" },
  { index: "09", filename: "IMG_0425.CR3", status: "kept", alt: "Iconic panoramic view from the summit ridge of Ukko-Koli over snow-laden candle spruces looking down across frozen Lake Pielinen at golden hour", src: "https://lh3.googleusercontent.com/aida-public/AB6AXuDnrMCx8SqhitgbUGgOKL8nIP2S5RQHPu1Y6gwHrjbFfMR3xXaMNxQoOmdAu90L6uwpdqQCC5R9cdZNznMOGkhF8C9D5yCw2n462lTnk7PTVUuUvhyHG_OJfmfnMuKhM809w2FCJgtlsgDM3j87OTtrYgEdJdp5dihZ2VozGj5gruZo-1Rb6iFs92liHjLkp-J9Q9RHWHezx5fJzD8Xsxuu9P15czFRpzSuc4esVGPhZi-z2bVudd4q" },
  { index: "10", filename: "IMG_0426.CR3", status: "undecided", alt: "Warm rustic interior of an authentic Finnish kelo log cabin with roaring fireplace, wool blankets, and cast iron tea kettle", src: "https://lh3.googleusercontent.com/aida-public/AB6AXuA8HMP_Y45ouAqu1ut7kSK4yG3Y1w4bQ4WXsnq0N1hPAHLCiGzBi7xvF1fmXgTTvW_jL0k-r78xqEucnMsCjROCRkgff88do_REoNqYY7pd1b0c8aH6T-I3PwwMy6EBsPske4qSWekKTMopXu-elu0b6LC_DH9rj6gnsvzxz35TTiTVrzFc6e7Vn_4nYfWx-C78Qek73rNl1x1egn1eVR_u5w2N6Z5hPRAFHrlwrSVYgFWmiB3nzsfV" },
  { index: "11", filename: "IMG_0427.CR3", status: "passed", alt: "Huskies pulling a sled across snow trail with missed focal point, heavy foreground blur and misaligned horizon", src: "https://lh3.googleusercontent.com/aida-public/AB6AXuDZkMWxM1q_EeyXVFjbZpSNNGc5UpBCS0kgNi8QATHhK-BceqmlDtjTYtzjy_SbGlq9oKeBMzwd8kwuXERsfasv9YIGKQ7QENDxTfwgpyOKiCTrLmJeBDqmij9a1dsaIQ7wed-vyMI2UIR02IlSGlOxh-kCP2jiGN1MnnBJSrbXt-vaSFWe78DOcTYaI9JljsixAReMER6HlcPeEarKJbtib5cdgsxNtNAimIjbT6HydOohYUeeo17d" },
  { index: "12", filename: "IMG_0428.CR3", status: "kept", alt: "Spectacular coronal aurora display with vibrant violet and green geomagnetic curtains undulating above an icy river in Kuusamo Finland", src: "https://lh3.googleusercontent.com/aida-public/AB6AXuAAvfSAp8jahTV1HV0WneX2uzkMZ5hbIUePJCpGSiMr2TmfUq8DZECHzr6h6_-8Jm8xmQA5EwJl8XQ8SLWgDKC0wdsBrFaniV_E6NG6QIqGlm9sCPeTBKvuNI6_iMhZaaGBMPWVRn-ik4CdnMsCOJkXu3Bn88txdIJlL5u4HU8EroL_UrwuFVtX3--9VxWSDTnLYrq0jZXsZbwqjorQgX8FYte4Z3p3O2svSqD0I4lqkvxOFdkYWmUs" },
  { index: "13", filename: "IMG_0429.CR3", status: "undecided", alt: "Massive turquoise-tinted frozen ice falls cascading down sheer canyon cliff walls in Korouoma Nature Reserve Posio Finland", src: "https://lh3.googleusercontent.com/aida-public/AB6AXuCvaCyNIMSSEVzKbYKAQ9su1qDOga8l0PqvsnatkC1QKcUjom4SpLEscItaKa8IKH7WF1TaKn2ruFNtW9-3QlQhfflQX17fODjuHjcjE9f1VfnoLXbZu5AQzVklkLS9H1SoUxLWDgyuFe6qcGbfCdkZveahEd8ZOUbzU5q8JhWMZMsMo2HBh9e4EDyT9zioqMd98Q9kSaVnQ0xgua9sJMLfJX2JTiSUYJmvUZZKLgg4tqFbnF2fadbO" },
  { index: "14", filename: "IMG_0430.CR3", status: "undecided", alt: "Curious Siberian Jay bird perched on a snowy pine branch in pristine taiga forest looking directly into camera lens", src: "https://lh3.googleusercontent.com/aida-public/AB6AXuCmPC1lcjo-kFljXqAcAZGn3OKanF-Z83uLA9CCxrI3XeGXBVKH4Smouh3hTIUKmEGkabIRa-arOrGasqT_c46Fq6adPGPUeD4BhHUxnmF8QGg5NIotThJsmh2NFYy1lHDYzHmPIkSityQLGv5pjE7lAjUWViEHHya8RYPH3nedJWyBIXT65SOIpp7CtgjQYkFXl_7deNAdxzIvO4KsH7MhCWbcGlZZdKkJHRyE3fQth8A--brGXUi2" },
  { index: "15", filename: "IMG_0431.CR3", status: "undecided", alt: "Crushed sea ice sheets floating in Helsinki south harbour with neoclassical cathedral dome silhouetted against twilight sky", src: "https://lh3.googleusercontent.com/aida-public/AB6AXuAyBp94OLTxHNvTyuq4sCwwnDZ_PvbRjMkDYie330-Juio_MyQM0Fr7m9ISBAHEHCAUQSWO8jq7S1ukQWV3vD-FEbhdUe14HwOQxlolQrxS3yYFyHO3-NCgaOx28UWu01v8z47aQcH_CuK7ShUizp52Mu3lzsmIshNQAN1jnfD1FwRWRjrZGH4nTYcPbAFlm0ZlISQF9UOu_zExqA4ru6JP2b2RlyxJYEFGM7EVpADtMp-3dtcMUHro" },
  { index: "16", filename: "IMG_0432.CR3", status: "kept", alt: "Surreal frozen sculptures of tykky rime snow encasing spruce trees on Riisitunturi fell summit under pastel pink Arctic twilight", src: "https://lh3.googleusercontent.com/aida-public/AB6AXuDzHbRap6Ftw76dBmuiQgvmVkab1FlTCvDcL2FmykQPWlDbZA_3tMz3TRpqKCCNi0cJpf8KJWCk3vmDHvNTfryVnX2H2d5607JtLNh2IIEEuNH_gL3UtE2L59bshAXRG9pmxtqUPKq0H62evP34jU69msVP0-3gByViF6aVuMI6MIkN8WQOKJt3J3kwkD3YHUY5apztjZKo1oZ9w268XMhiBhD71yOLNZCOUFycL-deFGqUVvbvLfOa" },
];
</script>

<template>
  <div class="flex flex-col w-full">
    <div
      class="sticky top-9 z-30 w-full bg-panel-strip/95 backdrop-blur-md px-space-lg py-2.5 flex flex-col gap-2 border-b border-divider"
    >
      <div class="flex items-center justify-between gap-space-md">
        <StatsSummary :reviewed="stats.reviewed" :total="stats.total" :chips="stats.chips" />
        <div class="flex items-center gap-2 text-[11px] text-outline font-light">
          <kbd class="px-1.5 py-0.5 rounded bg-surface-container border border-outline-delicate text-crumb-accent">1</kbd>
          <span class="text-on-surface-variant">Keep</span>
          <kbd class="px-1.5 py-0.5 rounded bg-surface-container border border-outline-delicate text-crumb-accent">2</kbd>
          <span class="text-on-surface-variant">Pass</span>
          <kbd class="px-1.5 py-0.5 rounded bg-surface-container border border-outline-delicate text-crumb-accent">Space</kbd>
          <span class="text-on-surface-variant">Toggle</span>
        </div>
      </div>

      <ProgressBar :segments="progressSegments" />

      <div class="flex items-center justify-between gap-space-md pt-0.5">
        <FilterTabs v-model="activeFilter" :tabs="filterTabs" />
        <div class="flex items-center gap-2.5 shrink-0">
          <ZoomToggle v-model="zoom" @full-preview="openFullPreview" />
          <div class="flex items-center gap-1 text-outline pl-1">
            <button
              class="w-7 h-7 flex items-center justify-center rounded-full hover:bg-surface-container hover:text-on-surface transition-colors"
              title="Adjust sort"
            >
              <span class="material-symbols-outlined text-[16px]">tune</span>
            </button>
            <button
              class="w-7 h-7 flex items-center justify-center rounded-full hover:bg-surface-container hover:text-on-surface transition-colors"
              title="Filter attributes"
            >
              <span class="material-symbols-outlined text-[16px]">sort</span>
            </button>
          </div>
        </div>
      </div>
    </div>

    <div class="w-full px-space-lg py-4 pb-16">
      <PhotoGrid :zoom="zoom" :photos="photos" />
    </div>

    <BottomStatusBar />
  </div>
</template>
