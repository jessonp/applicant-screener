import { createRouter, createWebHashHistory } from "vue-router";
import HiringRoundsList from "../views/HiringRoundsList.vue";
import CreateHiringRound from "../views/CreateHiringRound.vue";
import ScanResumes from "../views/ScanResumes.vue";
import CandidateResults from "../views/CandidateResults.vue";
import Settings from "../views/Settings.vue";

const router = createRouter({
  history: createWebHashHistory(),
  routes: [
    { path: "/", name: "hiring-rounds", component: HiringRoundsList },
    { path: "/settings", name: "settings", component: Settings },
    {
      path: "/hiring-rounds/new",
      name: "create-hiring-round",
      component: CreateHiringRound,
    },
    {
      path: "/hiring-rounds/:id/edit",
      name: "edit-hiring-round",
      component: CreateHiringRound,
    },
    {
      path: "/hiring-rounds/:id/scan",
      name: "scan-resumes",
      component: ScanResumes,
    },
    {
      path: "/hiring-rounds/:id/candidates",
      name: "candidate-results",
      component: CandidateResults,
    },
  ],
});

export default router;
