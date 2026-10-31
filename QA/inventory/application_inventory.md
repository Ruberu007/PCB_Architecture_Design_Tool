# Application inventory

Source commit: 96939d76898cf981240de410ef44ec74c065d97c on main

## Frontend routes

- `/`
- `/requirements`
- `/engineering-requirements`
- `/reference-architectures`
- `/architecture-comparison`
- `/functional-blocks`
- `/power-architecture`
- `/components`
- `/component-selection`
- `/verification`
- `/traceability`
- `/system-diagram`
- `/ai-settings`
- `/project-settings`

## Page implementations

- frontend/src/pages/AiSettingsPage.tsx
- frontend/src/pages/ArchitectureComparisonPage.tsx
- frontend/src/pages/ComponentSelectionPage.tsx
- frontend/src/pages/ComponentsPage.tsx
- frontend/src/pages/DashboardPage.tsx
- frontend/src/pages/DemoArchitectureComparisonPage.tsx
- frontend/src/pages/DemoComponentsPage.tsx
- frontend/src/pages/DemoEngineeringRequirementsPage.tsx
- frontend/src/pages/DemoFunctionalBlocksPage.tsx
- frontend/src/pages/DemoPowerArchitecturePage.tsx
- frontend/src/pages/DemoReferenceArchitecturesPage.tsx
- frontend/src/pages/DemoSelectionPage.tsx
- frontend/src/pages/DemoSystemDiagramPage.tsx
- frontend/src/pages/DemoTraceabilityPage.tsx
- frontend/src/pages/DemoVerificationPage.tsx
- frontend/src/pages/EngineeringRequirementsPage.tsx
- frontend/src/pages/FunctionalBlocksPage.tsx
- frontend/src/pages/PowerArchitecturePage.tsx
- frontend/src/pages/ProjectSettingsPage.tsx
- frontend/src/pages/ReferenceArchitecturesPage.tsx
- frontend/src/pages/RequirementsPage.tsx
- frontend/src/pages/SystemDiagramPage.tsx
- frontend/src/pages/TraceabilityPage.tsx
- frontend/src/pages/VerificationPage.tsx

## Discovered controls and forms

- frontend/src/components/comparison/ArchitectureEditor.tsx: Save architecture
- frontend/src/components/comparison/ComparisonWorkbench.tsx: Save engineer assessment, Refresh comparison, Retry, Save severity bands, Confirm selection
- frontend/src/components/comparison/CriteriaEditor.tsx: Save criteria and weights
- frontend/src/components/comparison/RiskEditor.tsx: Save risk for review
- frontend/src/components/completeness/CompletenessWorkbench.tsx: Retry, Refresh
- frontend/src/components/completeness/DependencyForm.tsx: Save Dependency Classification
- frontend/src/components/components/ComponentWorkbench.tsx: Retry, Save parameter review, Save candidate review, Import and verify component, Generate search criteria, Save ranking weights, Confirm candidate baseline
- frontend/src/components/components/ParameterForm.tsx: Save grounded parameter
- frontend/src/components/diagrams/SystemDiagramWorkbench.tsx: Retry, Refresh architecture and package status
- frontend/src/components/engineering/RequirementEditor.tsx: Save demo requirement
- frontend/src/components/functional/FunctionalForms.tsx: Save functional block, Save dependency, Save interface
- frontend/src/components/functional/FunctionalWorkbench.tsx: Retry functional architecture, Refresh functional architecture, Save issue review, Save requirement allocation, Confirm functional baseline approval
- frontend/src/components/power/PowerWorkbench.tsx: Retry, Create power architecture, Update power settings, Save issue review, Save power input, Confirm power baseline approval
- frontend/src/components/requirements/AnalysisIssues.tsx: Save answer
- frontend/src/components/requirements/RequirementWorkbench.tsx: Reload
- frontend/src/components/research/ResearchWorkbench.tsx: Refresh research, Retry
- frontend/src/components/selection/SelectionForm.tsx: Confirm engineer action
- frontend/src/components/selection/SelectionWorkbench.tsx: Retry, Retry, Confirm component architecture approval
- frontend/src/components/traceability/RelationshipForm.tsx: Create Relationship
- frontend/src/components/traceability/TraceabilityWorkbench.tsx: Retry, Refresh
- frontend/src/components/verification/VerificationWorkbench.tsx: Retry, Refresh, Record review, Approve verification report

## API registrations

Static endpoint inventory: ../api/api_inventory.json. Dynamic registration sources are separately identified; regex-discovered endpoints are not a claim of exhaustive method expansion.

## Database tables

- projects
- requirement_counters
- requirement_analyses
- engineering_requirements
- requirement_assumptions
- requirement_dependencies
- requirement_issues
- requirement_ai_conflicts
- requirement_ai_conflict_members
- research_counters
- research_sessions
- research_session_requirements
- research_queries
- research_query_requirements
- engineering_sources
- research_session_sources
- source_requirement_links
- source_chunks
- source_extraction_runs
- engineering_evidence
- requirement_evidence_links
- reference_architectures
- reference_architecture_sources
- reference_architecture_requirements
- reference_architecture_evidence
- system_architectures
- system_reference_links
- system_capabilities
- capability_requirements
- capability_evidence
- system_notes
- architecture_risks
- risk_evidence
- risk_settings
- comparison_sessions
- comparison_members
- comparison_criteria
- comparison_ratings
- rating_evidence
- comparison_evaluations
- comparison_results
- architecture_coverage
- comparison_scores
- architecture_recommendations
- architecture_selections
- selection_requirements
- selection_evidence
- functional_blocks
- functional_block_evidence
- functional_allocations
- functional_allocation_evidence
- functional_dependencies
- functional_dependency_evidence
- functional_interfaces
- functional_interface_evidence
- functional_revisions
- functional_issue_reviews
- functional_decompositions
- functional_validations
- functional_baselines
- functional_baseline_records
- functional_block_requirements
- power_architectures
- power_records
- power_links
- power_revisions
- power_calculations
- power_baselines
- power_issue_reviews
- electronic_components
- component_sources
- component_source_links
- component_source_chunks
- component_evidence
- component_parameters
- component_candidates
- component_search_plans
- component_research_sessions
- component_evaluations
- component_recommendations
- component_baselines
- component_review_records
- component_power_updates
- component_ranking_settings
- component_distributor_offers
- component_selections
- component_block_allocations
- component_selection_decisions
- component_alternatives
- component_integration_dependencies
- component_selection_exceptions
- component_selection_issue_reviews
- component_selection_audit_events
- component_selection_validations
- component_architecture_baselines
- component_baseline_revisions
- component_baseline_items
- component_selection_ai_reviews
- verification_plans
- verification_evidence_requirements
- requirement_implementation_links
- verification_manual_sources
- verification_manual_evidence
- verification_evidence_links
- verification_assumptions
- verification_assumption_links
- verification_runs
- verification_run_inputs
- verification_results
- verification_checks
- verification_check_requirements
- verification_calculations
- verification_issues
- verification_review_records
- verification_baselines
- verification_baseline_revisions
- verification_baseline_items
- verification_ai_suggestions
- verification_audit_events
- completeness_dependencies
- completeness_runs
- completeness_findings
- completeness_reviews
- completeness_resolutions
- completeness_baselines
- completeness_ai_suggestions
- completeness_dependency_revisions
- traceability_graphs
- traceability_node_index
- traceability_edge_index
- traceability_links
- traceability_link_revisions
- traceability_edge_reviews
- traceability_issue_reviews
- traceability_impacts
- traceability_impact_reviews
- traceability_baselines
- traceability_exports
- system_diagrams
- diagram_review_records
- final_architecture_baselines
- engineering_design_packages
- engineering_package_artifacts
- engineering_export_records
- diagram_validation_results

## Background services and exports

Manufacturer research and component research; verification run worker; engineering package queue; AI probe/analysis semaphores. Exports include M11 CSV/JSON, M12 SVG/PNG/JSON/CSV and frozen PDF/ZIP packages.

## Automated tests

Rust workspace unit/integration suites; frontend Vitest/jsdom suites; opt-in synthetic live API fixtures. Real Chromium QA navigation is separate from jsdom.

## Nested tabs

Verification: Requirement Verification, Hardware Completeness. Traceability: Overview, Matrix, Graph, Paths, Components, Evidence, Verification, Completeness, Change Impact, Issues, Review, History, Export. System Diagram: five diagram types, Engineering Review, Final Package. Additional runtime-discovered tabs are recorded in browser audit.

## Final execution inventory notes

Balanced route parsing identified 224 method/route patterns; 47 matched actual API calls. Runtime expressions are preserved explicitly rather than falsely expanded or marked PASS. There were 14 actual frontend routes, 111 indexed real screenshots, all-route laptop/tablet checks and an additional nested-tab/form audit. See browser_results.json, browser_interactions.json and responsive_results.json for controls and scoped outcomes.

## Form, editor and dialog components

- frontend/src/components/common/DetailPanel.tsx
- frontend/src/components/comparison/ArchitectureEditor.tsx
- frontend/src/components/comparison/CriteriaEditor.tsx
- frontend/src/components/comparison/RiskEditor.tsx
- frontend/src/components/completeness/DependencyForm.tsx
- frontend/src/components/components/ParameterForm.tsx
- frontend/src/components/components/ParameterValueEditor.tsx
- frontend/src/components/engineering/RequirementEditor.tsx
- frontend/src/components/functional/FunctionalForms.tsx
- frontend/src/components/power/PowerEditor.tsx
- frontend/src/components/requirements/RequirementForm.tsx
- frontend/src/components/selection/SelectionForm.tsx
- frontend/src/components/traceability/RelationshipForm.tsx
- frontend/src/components/verification/VerificationForms.tsx

## Authorization boundaries

Local loopback Host, explicit Origin allowlist and X-PCB-Client header. There is no multi-user identity/role subsystem; project-key scoping is not tenant authentication. Source content is not authoritative merely because its publisher is trusted.
