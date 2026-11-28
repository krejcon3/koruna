<script setup lang="ts">
import { computed } from 'vue'
import type { ResultRow } from '../api'
import { rankTeams, resultGroups, formatScore } from '../results'
const props=defineProps<{ teams:ResultRow[]; revealed:number; compact?:boolean }>()
const groups=computed(()=>resultGroups(rankTeams(props.teams)))
</script>
<template>
  <div class="projection-results" :class="{ 'projection-results-many': teams.length > 7, 'results-slide-compact': compact }" :style="compact ? { '--results-count': Math.max(1, teams.length), '--results-font': Math.min(14, 220 / Math.max(1, teams.length)) + 'px' } : undefined">
    <div class="slide-kicker">ÚJEZDSKÁ KORUNA</div><h1>Výsledky<span class="orange">.</span></h1>
    <div class="projection-ranking-board"><div v-for="(group, groupIndex) in groups" :key="group[0]?.rank" class="projection-ranking-group" :class="{ 'ranking-unrevealed': groupIndex < groups.length-revealed }" :aria-hidden="groupIndex < groups.length-revealed"><div v-for="team in group" :key="team.registration_id" class="projection-ranking-row"><strong>{{team.rank}}.</strong><span>{{team.team_name}}</span><b>{{formatScore(team.score_half!)}} b</b></div></div></div>
  </div>
</template>
