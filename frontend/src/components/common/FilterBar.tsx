import { Search, SlidersHorizontal } from 'lucide-react';
import type { ReactNode } from 'react';
import { plain } from '../../utils/format';
export function FilterBar({
  search,
  onSearch,
  placeholder = 'Search…',
  children,
  count,
}: {
  search: string;
  onSearch: (value: string) => void;
  placeholder?: string;
  children?: ReactNode;
  count?: number;
}) {
  return (
    <div className="filter-bar">
      <div className="search-field">
        <Search size={15} aria-hidden="true" />
        <input
          aria-label={placeholder}
          placeholder={placeholder}
          value={search}
          onChange={(event) => onSearch(event.target.value)}
        />
      </div>
      <SlidersHorizontal size={15} className="filter-icon" aria-hidden="true" />
      {children}
      {count !== undefined && <span className="filter-count">{count} results</span>}
    </div>
  );
}
export function FilterSelect({
  label,
  value,
  onChange,
  options,
}: {
  label: string;
  value: string;
  onChange: (value: string) => void;
  options: string[];
}) {
  return (
    <select
      aria-label={`Filter by ${label}`}
      value={value}
      onChange={(event) => onChange(event.target.value)}
    >
      <option value="">All {label.toLowerCase()}</option>
      {options.map((option) => (
        <option key={option} value={option}>
          {plain(option)}
        </option>
      ))}
    </select>
  );
}
