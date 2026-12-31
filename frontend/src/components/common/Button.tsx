import { Slot } from '@radix-ui/react-slot';
import { cva, type VariantProps } from 'class-variance-authority';
import type { ButtonHTMLAttributes } from 'react';
import { cn } from '../../utils/cn';

const variants = cva('button', {
  variants: {
    variant: {
      primary: 'button-primary',
      secondary: 'button-secondary',
      ghost: 'button-ghost',
      danger: 'button-danger',
    },
    size: { default: '', small: 'button-small', large: 'button-large', icon: 'button-icon' },
  },
  defaultVariants: { variant: 'secondary', size: 'default' },
});
type Props = ButtonHTMLAttributes<HTMLButtonElement> &
  VariantProps<typeof variants> & { asChild?: boolean };
/** Locally owned shadcn-style primitive: Radix Slot + CVA + Tailwind class merging. */
export function Button({ className, variant, size, asChild, type = 'button', ...props }: Props) {
  const Component = asChild ? Slot : 'button';
  return (
    <Component
      className={cn(variants({ variant, size }), className)}
      type={asChild ? undefined : type}
      {...props}
    />
  );
}
