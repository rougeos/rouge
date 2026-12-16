import {forwardRef, useMemo} from "react";
import type {
  ComponentProps,
  ComponentRef,
  ComponentType,
  ElementType,
  JSX,
  ReactNode,
} from "react";
import {allIntrinsicElements} from "./elements.ts";
import {tiwiComponentSymbol} from "./types.ts";
import type {
  ElementWithTiwiProps,
  IntrinsicElementsBuilderMap,
  PropsWithoutVariants,
  Tiwi,
  TiwiComponentProps,
  TiwiExoticComponent,
  TiwiFunction,
  TiwiProps,
  TiwiVariantDefinition,
  TiwiVariantsProp,
} from "./types.ts";

//
// Variants helpers.
//

function variantsToMap<T extends string>(variants: TiwiVariantsProp<T>) {
  const result = new Map<string, boolean>();
  if (!variants) {
    return result;
  }

  if (typeof variants === "string") {
    result.set(variants, true);
    return result;
  }

  if (Array.isArray(variants)) {
    variants.filter(isString).forEach(variant => result.set(variant, true));
    return result;
  }

  Object.keys(variants).forEach(name => {
    const value = (variants as Record<string, unknown>)[name];
    if (typeof value === "boolean") {
      result.set(name, value);
    }
  });
  return result;
}

//
// Component factory.
//

function isTiwiComponent(
  Element: ElementType<any>
): Element is TiwiExoticComponent<any, any, any, any> {
  return Element && (Element as any)[tiwiComponentSymbol] === true;
}

function isString(value: unknown): value is string {
  return typeof value === "string";
}

interface CompiledBooleanVariant {
  type: "boolean";
  name: string;
  className: string;
  directPropIndex: number;
}

interface CompiledGroupVariant {
  type: "group";
  values: ReadonlyMap<string, string>;
  directPropIndex: number;
}

type CompiledVariant = CompiledBooleanVariant | CompiledGroupVariant;

interface CompiledSegment {
  className: string;
  variants: ReadonlyArray<CompiledVariant>;
}

function compileTemplate(
  classNames: TemplateStringsArray,
  variantDefinitions: ReadonlyArray<TiwiVariantDefinition>
) {
  const directPropNames: string[] = [];
  const directPropIndexes = new Map<string, number>();
  const defaultVariants = new Map<string, string | boolean>();

  const getDirectPropIndex = (variantName: string) => {
    const propName = `$${variantName}`;
    const currentIndex = directPropIndexes.get(propName);
    if (currentIndex !== undefined) {
      return currentIndex;
    }

    const index = directPropNames.length;
    directPropNames.push(propName);
    directPropIndexes.set(propName, index);
    return index;
  };

  const segments = classNames.map((className, index): CompiledSegment => {
    const variantDefinition = variantDefinitions[index - 1];
    if (!variantDefinition) {
      return {className, variants: []};
    }

    const definitionEntries = Object.entries(variantDefinition);
    const defaultVariantDefinition = definitionEntries.find(
      ([name]) => name === "$defaultVariants"
    )?.[1];
    if (
      defaultVariantDefinition &&
      typeof defaultVariantDefinition === "object"
    ) {
      Object.entries(defaultVariantDefinition).forEach(([name, value]) => {
        if (isString(value) || typeof value === "boolean") {
          defaultVariants.set(name, value);
        }
      });
    }

    const variants = definitionEntries.flatMap(
      ([variantName, variantDefinitionValue]): CompiledVariant[] => {
        if (variantName === "$defaultVariants") {
          return [];
        }

        if (isString(variantDefinitionValue)) {
          return [
            {
              type: "boolean",
              name: variantName,
              className: variantDefinitionValue,
              directPropIndex: getDirectPropIndex(variantName),
            },
          ];
        }

        if (!variantDefinitionValue) {
          return [];
        }

        const values = new Map(
          Object.entries(variantDefinitionValue).filter(
            (entry): entry is [string, string] => isString(entry[1])
          )
        );
        return [
          {
            type: "group",
            values,
            directPropIndex: getDirectPropIndex(variantName),
          },
        ];
      }
    );

    return {className, variants};
  });

  const defaultVariantValues = directPropNames.map(propName =>
    defaultVariants.get(propName.slice(1))
  );

  return {defaultVariantValues, directPropNames, segments};
}

interface IntermediateProps<T extends string> extends TiwiProps {
  variants?: TiwiVariantsProp<T>;
  [key: string]: unknown;
}

type JSXFunction = (
  type: ComponentType,
  props: Record<string, any> | undefined | null
) => ReactNode;

/**
 * Merges the class values of a component, in declaration order (base and
 * variant segments, then the inline `className`), into the value handed to the
 * element's `className`. The web and native entries pass `cn`; another
 * renderer can pass its own (for example one that merges compiled style
 * objects by property).
 */
export type TiwiMergeFunction = (
  classNames: ReadonlyArray<string | undefined>
) => unknown;

export function buildTiwiBase(
  createElement: JSXFunction,
  merge: TiwiMergeFunction
): TiwiFunction {
  const build = <E extends ElementType>(Element: ElementWithTiwiProps<E>) => {
    type TVariant =
      E extends TiwiExoticComponent<any, any, infer T, any> ? T : never;

    return (
      classNames: TemplateStringsArray,
      ...variantDefinitions: TiwiVariantDefinition[]
    ) => {
      type Props = PropsWithoutVariants<ComponentProps<E>>;
      type Ref = ComponentRef<E>;
      const AnyElement = Element as any;
      const isTiwi = isTiwiComponent(Element);
      const {defaultVariantValues, directPropNames, segments} = compileTemplate(
        classNames,
        variantDefinitions
      );

      const component = forwardRef<Ref, Props & TiwiComponentProps<TVariant>>(
        (props, ref) => {
          const intermediateProps = props as IntermediateProps<TVariant>;
          const {className, variants, ...allOtherProps} = intermediateProps;
          const directVariantValues = directPropNames.map(
            propName => intermediateProps[propName]
          );

          const mergedClassName = useMemo(() => {
            const legacyVariants = variantsToMap(variants);
            const allClassNames: string[] = [];

            segments.forEach(segment => {
              segment.variants.forEach(variant => {
                const directProp = directVariantValues[variant.directPropIndex];
                const defaultVariant =
                  defaultVariantValues[variant.directPropIndex];

                if (variant.type === "boolean") {
                  const legacyVariant = legacyVariants.get(variant.name);
                  const isEnabled =
                    directProp !== undefined
                      ? directProp === true
                      : (legacyVariant ?? defaultVariant === true);

                  if (isEnabled) {
                    allClassNames.push(variant.className);
                  }
                  return;
                }

                const selectedVariant =
                  directProp === undefined ? defaultVariant : directProp;
                if (!isString(selectedVariant)) {
                  return;
                }

                const variantValue = variant.values.get(selectedVariant);
                if (variantValue) {
                  allClassNames.push(variantValue);
                }
              });

              allClassNames.push(segment.className);
            });

            return merge([...allClassNames, className]);
            // The number and order of direct variant props are compiled once.
            // eslint-disable-next-line react-hooks/exhaustive-deps
          }, [className, variants, ...directVariantValues]);

          if (isTiwi) {
            return createElement(AnyElement, {
              ...allOtherProps,
              ref: ref,
              className: mergedClassName,
              variants: variants,
            });
          }

          const otherProps: Record<string, unknown> = {};
          for (const key in allOtherProps) {
            if (
              Object.prototype.hasOwnProperty.call(allOtherProps, key) &&
              !key.startsWith("$")
            ) {
              otherProps[key] = allOtherProps[key];
            }
          }

          return createElement(AnyElement, {
            ...otherProps,
            ref: ref,
            className: mergedClassName,
          });
        }
      ) as TiwiExoticComponent<ComponentProps<E>, Ref, TVariant>;

      component[tiwiComponentSymbol] = true;
      component.displayName = (() => {
        if (typeof Element === "string") {
          return (component.displayName = `tiwi.${Element}`);
        }

        const name = Element.displayName || Element.name || "";
        return (component.displayName = `tiwi(${name})`);
      })();

      return component;
    };
  };

  return build as TiwiFunction;
}

//
// Add intrinsic components to function.
//

export function buildTiwi(
  createElement: JSXFunction,
  merge: TiwiMergeFunction
): Tiwi {
  const tiwiBase = buildTiwiBase(createElement, merge);

  if (typeof navigator === "object" && navigator.product === "ReactNative") {
    return tiwiBase as Tiwi;
  }

  const intrinsicElementsFunctions = allIntrinsicElements.reduce(
    <K extends keyof JSX.IntrinsicElements>(
      result: IntrinsicElementsBuilderMap,
      DomElement: K
    ) => {
      result[DomElement] = (tiwiBase as any)(DomElement);
      return result;
    },
    {} as IntrinsicElementsBuilderMap
  );

  return Object.assign(tiwiBase, intrinsicElementsFunctions);
}
