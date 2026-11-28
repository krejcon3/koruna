import type { ResultRow } from './api'
export type RankedTeam = ResultRow & { rank:number }
export function rankTeams(teams:ResultRow[]):RankedTeam[] {
  const sorted=teams.filter((t):t is ResultRow & {score_half:number}=>t.score_half!==null).slice().sort((a,b)=>b.score_half-a.score_half || a.team_name.localeCompare(b.team_name,'cs'))
  return sorted.map((t,i)=>({...t,rank:i>0 && sorted[i-1]!.score_half===t.score_half ? sorted.findIndex(v=>v.score_half===t.score_half)+1:i+1}))
}
export function resultGroups(teams:RankedTeam[]):RankedTeam[][] {
  const groups:RankedTeam[][]=[]
  for(const team of teams){const last=groups[groups.length-1];if(last && last[0]!.rank===team.rank)last.push(team);else groups.push([team])}
  return groups
}
export function formatScore(half:number){return String(half/2).replace('.',',')}
