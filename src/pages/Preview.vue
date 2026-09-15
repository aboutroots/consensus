<script setup lang="ts">
import { ref } from "vue";
import { useRouter } from "vue-router";
import GalleryControlStrip from "@/components/GalleryControlStrip.vue";
import PhotoViewer from "@/components/PhotoViewer.vue";

const router = useRouter();
const zoom = ref<"sm" | "md" | "lg">("md");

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

const hints = [
  { keys: ["←", "→"], label: "Step" },
  { keys: ["1"], label: "Keep" },
  { keys: ["2"], label: "Reject" },
  { keys: ["Space"], label: "Advance" },
  { keys: ["Esc"], label: "Grid" },
];

const decisions: { name: string; decision: string; tone: "primary" | "secondary" }[] = [
  { name: "Micha", decision: "Kept", tone: "primary" },
  { name: "Edytka", decision: "Kept", tone: "secondary" },
];

const thumbnails: {
  src: string;
  alt: string;
  number: number;
  state: "keep" | "maybe" | "reject" | "pending";
}[] = [
  { number: 39, state: "keep", alt: "Finnish pine forest along lakeside trail at twilight with golden moss and soft evening mist.", src: "https://lh3.googleusercontent.com/aida-public/AB6AXuDtWY7XEPDXxpDlgvPtjbuKgI9Cks9XgtI3hKPStHTNH201KtoS9LvM7GFT_pT6rcRrxcXoEkMkaolGe5dcDi3Mpxe-_cBWxKQPIcKjx9GP52OrhpCyWb51VXh-pIR-3YpnhkxGZribEqJ9t69JUjQSwno8k33t-mOBCJTp2K0vph1CvnCFOKYP1MsSZ6DElRI8Kw7cIr81-AVr7PljTwY5VqK44sOgB4PFreOAz60-Hc_m0NVO3oQI" },
  { number: 40, state: "keep", alt: "Wide shot of red Finnish wooden sauna cabin by the water edge under early evening twilight.", src: "https://lh3.googleusercontent.com/aida-public/AB6AXuCeiqpldwoCyvwJtkvPYnOgo-9SK1Uv8oypJhA1kGDeBz8poLRV460U-R57XzEZYxCJTaA_05ASi9trZFq0kSbFYjASY0Lg4EK45h64OOC-YWPB4SR2-xleFc_V-aSbfUP98oiEB4xM-GZJPcGScP7MKH_gdUUnOv6v5BwSvN631vH0qmZnp7tfmlr6QJVmgDg9hzVDE6fjEdyZOxtwrm0HjedY7Bmk5t-j584SqfULj7lK0ESgLASV" },
  { number: 41, state: "maybe", alt: "Canoe gently tied to a rustic weathered wooden jetty on calm Finnish waters.", src: "https://lh3.googleusercontent.com/aida-public/AB6AXuBwvWyoWKY4hqjAQ__5wJxrMBorqOr2RfxFNolchzWiCb02FwimQjZT273fvQRuO_LDvsZioR2To5UR7vbbeDSmUkjBK9EjWx6q6owgeACnDE10IXK4Rq7pfAze0IXuAsS9iOU3CkZL_pfAVIIlJ769LBes0_T3jhBT8u8CqVywZ3gHNe4V1YgcYzvP32wza4E_xWUvhg14fYOwoMpZSrp0-orzCGXg1o01hO1pmbKaeniY64NUIm_h" },
  { number: 42, state: "keep", alt: "Close thumbnail view of Lake Saimaa sunset mirroring violet clouds and silhouette pine trees.", src: "https://lh3.googleusercontent.com/aida-public/AB6AXuBCAsbdslyKxIlb6Z6nWzUJ0jr_OE31yItBiYE07ZqzRTQXxZaiwV1xX9n4FwtEOXFGoasZJsj6MHcCOAqz2q86_GhCb2tXjS6G3clmaOM8DWEw8Y3qDMvAB7_UNBCoQwRH-rBupqH8mmr0IjpK79oDEf0s2Ok20zXdvmfi7WjtWCVA0hmCPeIrGIw3vK50e54CiR5oT8pbSqf4CsmWGSh1FnKax-0mSn_YFQfx6zws9JodkBu6x92_" },
  { number: 43, state: "pending", alt: "Close-up macro of Finnish wild lingonberries covered in evening dew drops on mossy forest ground.", src: "https://lh3.googleusercontent.com/aida-public/AB6AXuAVk1Exo41Tt2LMIid6Ha0H5yhBR_03fonld-BbPV0jDno320X1KAczBCgtRq0Mpk3LZKJD94U-QgmwbO0MEZK-gxmFq1L8K-wh7KJuSUlsVlV_9cKUA-mrr5o9C-EmcpUr2FPrGsY25ig-_N8j89zI1IOnHJFlR3Bm1uzT7uECh6V5C9K0K89XhHk0lbslcxN350B4HcVsIsjFQfneK0HhhUp8aPHNWYQrw3PwNvsw63fvx4_F4Usi" },
  { number: 44, state: "pending", alt: "Wooden rowboat gliding silently over still Finnish lake at deep twilight hour.", src: "https://lh3.googleusercontent.com/aida-public/AB6AXuBWRwdR01gifQwqR4sWK7-xcvZMVbiQGr4tWmQbUcDyo84lsTUc4xc22j5AI8wBRqT2B-THY4NrWKcUtRmV04J6z_2Y6IREqvNjgoADZK7W2TRfDzC3-yc84HsHT6mCJwgnZV8UWKkbb1jrsGzsDDfSD_qC_BOhG8Adzw1bKRVrkeKs4Y95ShjAquVZosBSAXESjmKLgABgfFMZ_afDfrji3CDVqnGM5j5oBAkVwikH-yirjczNz2db" },
  { number: 45, state: "reject", alt: "Granite glacial boulders on the Finnish shoreline bathed in subtle peach sunset reflection.", src: "https://lh3.googleusercontent.com/aida-public/AB6AXuDYUvzZG2G4VtaUh_x7chlgZDJgaXcRNnsBUVJxzQOBhBmZbJo366n8P9FnAe3_3Ifl8ksNmTKOZ77B9A-wbJCJOo05mayNXRDgd-CJqufq9E2-sOilad7B-rG8aJmgwdRZRdGWpWZOYLg_j4QhnGs-CuOoypKnZY9Xa7VxrnBGmZce6D0obA8rdua4tH7hCfsxV_sgdCZPwlEysAYPlTbEPkCeaDyqr3PYJlqUf1HhNXsyMOwrSu76" },
  { number: 46, state: "pending", alt: "Aerial drone perspective looking down onto Finnish archipelago islands surrounded by crystal dark water.", src: "https://lh3.googleusercontent.com/aida-public/AB6AXuAz0jobn00o41WgFc-ySYdqeoa8hNq6s3rA5enskFAWirPXYDQQy9peR8wvMHm_FdmVyOYAduowj081wpszuh_vvbmZQTwaw_Y1hIcTh7Hma8EgqtZF4gMLbJzamA6EyOqbx8StVre9KgueBgWEJbo13oU1OKjVI3eKOOEqIseSSahIF1FCxzPiZHzRO52BfKYO8rTlVIJwM8ZZAChlaRoAIXBGW1o7eE7euIN9F5FQv58oQLDDiezK" },
  { number: 47, state: "pending", alt: "Silhouetted pines against a soft green aurora borealis band starting to glow above the northern Finnish lake horizon.", src: "https://lh3.googleusercontent.com/aida-public/AB6AXuDfF9MOXPgxngh6kSWx2nz9ZSO-xoyHlRFUHpT2Nu7iojm2Zt2YFCQtQUN15CzDHMMJTYs7vTmdtGRKUelkEylJo-8YH9T9AciNU1aL5LomGrSZTcrAf_KCsUn7EqNdniPgIo_WXEKMtOxfIQa59jk_MOr7ELh8nuoTvQw9bsoaqkMQlXJ6X9RJtJ-EDS-MifAbgvIzDUJRVjAQ4FA-k8pcsXWRGb-SgL_baW4GhHO7WhnbZOGBQYyp" },
];

function handleSelect(number: number) {
  console.debug(`Select thumbnail #${number}`);
}
</script>

<template>
  <div class="flex flex-col w-full h-[calc(100vh-2.25rem-2rem)]">
    <GalleryControlStrip
      :reviewed="stats.reviewed"
      :total="stats.total"
      :chips="stats.chips"
      :segments="progressSegments"
      :tabs="[]"
      active-filter=""
      :zoom="zoom"
      :show-filters="false"
      @update:zoom="zoom = $event"
      @full-preview="openFullPreview"
    />
    <PhotoViewer
    session-name="Joint Triage"
    pool-label="Union Pool (170)"
    filename="IMG_0582_RAW.CR3"
    index-label="(42 of 170)"
    :decisions="decisions"
    image-src="https://lh3.googleusercontent.com/aida-public/AB6AXuCVS1CQZFcRJxPvDdwc3XxhIWDq-DIgz2w4QBrY3mnrJizKIvAFZtBhiubk0GvemN8VsuocYZErpbSzfo-gtpRlzjamUgjew5QJHs-pshOgkkQK51FD3V5_ImdnqSL1Kyxpixzm2wqX0iOtcdN-6bQ6LjcrEKnk-1DNKl8NR9OiCjphe1LhoyO5HfERhijqSZgE7-IRZySdOBIUA0hGsBwjRpX1GglxQkb7s5RdXR3ZRi9vdoxX8GEP"
    image-alt="Stunning ultra-sharp dusk view of Lake Saimaa in Finland with completely glass-calm deep blue water reflecting a dramatic violet and peach twilight sky, dense silhouettes of pine and birch forest along granite rocky shorelines, crisp mist floating softly over the water surface, exquisite color fidelity, subtle natural dark vignette, professional medium-format photographic composition."
    camera="EOS R5"
    focal-length="35mm"
    aperture="ƒ/1.8"
    shutter="1/250s"
    iso="ISO 200"
    status-label="Joint Keep"
    :hints="hints"
    :thumbnails="thumbnails"
    :active-number="42"
    @select="handleSelect"
  />
  </div>
</template>
