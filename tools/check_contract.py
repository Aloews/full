"""Static check that browser controls and API route contracts remain connected."""
from pathlib import Path
import re

ROOT = Path(__file__).resolve().parents[1]
api = (ROOT / "crates/api/src/main.rs").read_text(encoding="utf-8")
client = (ROOT / "web/app.js").read_text(encoding="utf-8")
domain = (ROOT / "crates/game-core/src/lib.rs").read_text(encoding="utf-8")
html = (ROOT / "web/index.html").read_text(encoding="utf-8")

routes = set(re.findall(r'\.route\("(/api/[^\"]+)"', api))
required_routes = {
    "/api/runs", "/api/runs/{run_id}", "/api/runs/{run_id}/spin", "/api/runs/{run_id}/nudge",
    "/api/runs/{run_id}/absorb", "/api/runs/{run_id}/promotion", "/api/runs/{run_id}/lock",
    "/api/runs/{run_id}/battle", "/api/runs/{run_id}/next-wave", "/api/runs/{run_id}/core",
    "/api/runs/{run_id}/item", "/api/runs/{run_id}/event", "/api/runs/{run_id}/route",
}
missing_routes = sorted(required_routes - routes)
if missing_routes:
    raise SystemExit(f"API route contract missing: {missing_routes}")
for endpoint in ("spin", "nudge", "absorb", "promotion", "lock", "battle", "next-wave", "core", "item", "event", "route"):
    if f"/{endpoint}" not in client:
        raise SystemExit(f"browser action missing API call suffix: /{endpoint}")


if 'data-action="route-choice"' not in client or "choose_route" not in api:
    raise SystemExit("branching route choice flow is not connected")
if "JourneyRouteRequired" not in api or "pending_route" not in client:
    raise SystemExit("route progression gate or browser state is missing")

if "pub enum UnitTrait" not in domain or "pub enum UnitImprint" not in domain:
    raise SystemExit("typed unit traits or imprints are missing")
if "migrate_legacy_state" not in domain or "ruleset_version: 4" not in domain:
    raise SystemExit("v4 unit build and promotion-path save migration is missing")
if "unit.traits" not in client or "unit.imprints" not in client:
    raise SystemExit("unit trait and imprint flow is missing")
if "UnitImprint::Spellpower" not in domain or "UnitImprint::Mending" not in domain:
    raise SystemExit("cross-class Spellpower or Mending imprint ability is missing")
if "rolled_trait == UnitTrait::Stout" not in domain:
    raise SystemExit("Stout health bonus is missing from recruitment or save migration")
if "from_legacy_name" not in domain:
    raise SystemExit("legacy imprint migration is missing")
if "imprint_slot_capacity" not in domain or "imprint_rank_bonus" not in domain:
    raise SystemExit("ranked imprint capacity or combat effects are missing")

if "pub enum PromotionNode" not in domain or "fn second_promotion_choices" not in domain:
    raise SystemExit("typed two-stage promotion tree is missing")
if "unit.promotion_path" not in client or "promotion-path" not in client:
    raise SystemExit("promotion path is not displayed on unit cards")
if "PromotionChoiceRequired" not in domain or "PromotionChoiceRequired" not in api:
    raise SystemExit("mandatory promotion progression gate is missing")

if "pub struct FormationPosition" not in domain or "fn select_target_index" not in domain:
    raise SystemExit("typed tactical formation or lane-aware target selector is missing")
if domain.count("position: Some(unit.position)") < 2:
    raise SystemExit("battle report must include ally and enemy formation snapshots")
if "unit.position?.row" not in client or "unit.position?.lane" not in client:
    raise SystemExit("pixel battlefield does not render server-authored formation positions")
if "target.position.lane + 1" not in domain or "boss_telegraph" not in client:
    raise SystemExit("target-specific boss telegraph is not connected to the battlefield")
if "function playBattleReplay(report)" not in client:
    raise SystemExit("battle replay renderer is missing")
legacy_event_kinds = ("move", "attack", "critical", "ability", "leak")
for kind in legacy_event_kinds:
    if f"'{kind}'" not in client:
        raise SystemExit(f"legacy production battle event is not rendered: {kind}")
if "spatialKinds.includes(lastEvent.kind)" not in client:
    raise SystemExit("legacy battle events are not connected to the pixel battlefield replay")
if 'data-action="journey-choice"' not in client or "resolve_event" not in api:
    raise SystemExit("journey event choice flow is not connected")
if "resolve_journey_event" not in api or "JourneyEventRequired" not in api:
    raise SystemExit("journey event persistence or next-wave gate is missing")

ids = set(re.findall(r'id="([a-z0-9-]+)"', html))
selectors = set(re.findall(r"\$\('([a-z0-9-]+)'\)", client))
dynamic_ids = {"next-wave", "restart", "start-battle", "battlefield"}
missing_ids = sorted(selectors - ids - dynamic_ids)
if missing_ids:
    raise SystemExit(f"browser references DOM IDs not present in the shell: {missing_ids}")
for dynamic_id in dynamic_ids:
    if f'id="{dynamic_id}"' not in client:
        raise SystemExit(f"browser dynamic control is not rendered: {dynamic_id}")
for asset in ("/app.js", "/style.css", "/pixel.css"):
    if asset not in api:
        raise SystemExit(f"API static asset route missing: {asset}")
    if not (ROOT / "web" / asset.lstrip("/")).is_file():
        raise SystemExit(f"static asset not found: {asset}")
if 'href="/pixel.css"' not in html:
    raise SystemExit("pixel overrides are not loaded after the base stylesheet")

print(f"Contract OK: {len(required_routes)} API routes, {len(selectors)} DOM selectors, static assets present.")
