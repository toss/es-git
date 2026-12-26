// TODO: Migrate to https://docs.grit.io/

const options = {
  quote: 'single',
  trailingComma: false,
};

/**
 * @param {import('jscodeshift').FileInfo} file
 * @param {import('jscodeshift').API} api
 * @returns {string}
 */
export default function transform(file, { j }) {
  if (!file.path.endsWith('.d.ts')) {
    return file.source;
  }
  let source = file.source;
  source = transformStringEnums(source, j, ['CredentialType']);
  source = transformCredentialUnion(source, j);
  source = transformIteratorClasses(source, j);
  source = transformErrorClasses(source, j, ['GitError']);
  source = transformErrorInterfaces(source, j, ['PushRejectedError', 'PullConflictError']);
  source = transformSymbolMethods(source, j, 'iterator', ITERABLE_CLASSES);
  source = transformSymbolMethods(source, j, 'dispose', DISPOSABLE_CLASSES);
  source = unwrapOptionsArguments(source);
  source = transformConstructors(source, j, ['GitError']);
  return source;
}

/**
 * Error classes are created in JavaScript as `class extends Error` and only declared
 * through `#[napi]` structs, which cannot express a superclass.
 * @param {string} source
 * @param {import('jscodeshift').API.j} j
 * @param {string[]} names
 * @returns {string}
 */
function transformErrorClasses(source, j, names) {
  const classes = j(source).find(j.ClassDeclaration, node => names.includes(node.id.name));
  if (classes.length !== names.length) {
    throw new Error(`Expected error classes: ${names.join(', ')}`);
  }
  return classes
    .forEach(path => {
      path.node.superClass = j.identifier('Error');
    })
    .toSource(options);
}

/**
 * Errors that are plain `Error`s with extra fields are declared through `#[napi(object)]` structs.
 * @param {string} source
 * @param {import('jscodeshift').API.j} j
 * @param {string[]} names
 * @returns {string}
 */
function transformErrorInterfaces(source, j, names) {
  const interfaces = j(source).find(j.TSInterfaceDeclaration, node => names.includes(node.id.name));
  if (interfaces.length !== names.length) {
    throw new Error(`Expected error interfaces: ${names.join(', ')}`);
  }
  return interfaces
    .forEach(path => {
      path.node.extends = [j.tsExpressionWithTypeArguments(j.identifier('Error'))];
    })
    .toSource(options);
}

/**
 * `OptionsArg<T>` and `FormerBooleanArg<T>` of `src/options.rs` only check the argument, which has the type `T`.
 * `FormerSignalArg` is an argument that callers must not pass.
 * @param {string} source
 * @returns {string}
 */
function unwrapOptionsArguments(source) {
  return source
    .replaceAll(/\b(?:OptionsArg|FormerBooleanArg)<(\w+)>/g, '$1')
    .replaceAll(/, \w+\?: FormerSignalArg \| undefined \| null/g, '');
}

/**
 * Declare a private constructor on each class except `constructible`: the others throw on `new`.
 * @param {string} source
 * @param {import('jscodeshift').API.j} j
 * @param {string[]} constructible
 * @returns {string}
 */
function transformConstructors(source, j, constructible) {
  const offsets = [];
  j(source)
    .find(j.ClassDeclaration, node => !constructible.includes(node.id.name))
    .forEach(({ node }) => {
      if (!node.body.body.some(member => member.kind === 'constructor')) {
        offsets.push(node.body.start + 1);
      }
    });
  return offsets
    .sort((a, b) => b - a)
    .reduce((result, offset) => `${result.slice(0, offset)}\n  private constructor();${result.slice(offset)}`, source);
}

/**
 * Classes that `src/iterable.rs` makes iterable at runtime by aliasing `[Symbol.iterator]`
 * to the listed method. Keep in sync with `ITERABLE_CLASSES` there.
 */
const ITERABLE_CLASSES = {
  Blame: 'iter',
  Config: 'entries',
  Index: 'entries',
  Rebase: 'iter',
  Reflog: 'iter',
  Revwalk: 'iter',
  StashList: 'iter',
  Statuses: 'iter',
  Tree: 'iter',
};

/**
 * Classes that `src/iterable.rs` makes disposable at runtime by aliasing `[Symbol.dispose]` to the listed method.
 * Keep in sync with `DISPOSABLE_CLASSES` there. `@types/node` declares the symbol.
 */
const DISPOSABLE_CLASSES = {
  Repository: 'close',
};

/**
 * Declare `[Symbol.<symbolName>]()` on each class in `classes`, returning the same type as the
 * method it aliases. The member is spliced into the text so recast does not reprint the class bodies.
 * @param {string} source
 * @param {import('jscodeshift').API.j} j
 * @param {string} symbolName
 * @param {Record<string, string>} classes
 * @returns {string}
 */
function transformSymbolMethods(source, j, symbolName, classes) {
  const insertions = [];
  j(source)
    .find(j.ClassDeclaration, node => Object.hasOwn(classes, node.id?.name))
    .forEach(path => {
      const node = path.node;
      const methodName = classes[node.id.name];
      const method = node.body.body.find(
        member => member.type === 'TSDeclareMethod' && !member.computed && member.key.name === methodName
      );
      const returnType = method?.returnType?.typeAnnotation;
      if (!returnType) {
        throw new Error(`Expected ${node.id.name}.${methodName}() with a return type`);
      }
      const declared = node.body.body.some(
        member => member.computed && member.key.type === 'MemberExpression' && member.key.property.name === symbolName
      );
      insertions.push({
        declared,
        name: node.id.name,
        offset: node.body.end - 1,
        text: `  [Symbol.${symbolName}](): ${source.slice(returnType.start, returnType.end)}\n`,
      });
    });

  const missing = Object.keys(classes).filter(name => !insertions.some(i => i.name === name));
  if (missing.length > 0) {
    throw new Error(`Expected classes with [Symbol.${symbolName}]: ${missing.join(', ')}`);
  }
  return insertions
    .filter(insertion => !insertion.declared)
    .sort((a, b) => b.offset - a.offset)
    .reduce((result, { offset, text }) => result.slice(0, offset) + text + result.slice(offset), source);
}

/**
 * `#[napi(iterator)]` classes are generated as `extends Iterator<Yield, Return, Next>`,
 * but the global `Iterator` only exists as an extendable class when the esnext.iterator
 * lib is loaded. Under a plain ES2022 target it resolves to the ES2015 `Iterator`
 * interface, which a class cannot `extends`. Declare the class separately from
 * the IteratorObject interface so iterator helpers remain available in ESNext.
 * @param {string} source
 * @param {import('jscodeshift').API.j} j
 * @returns {string}
 */
function transformIteratorClasses(source, j) {
  const iteratorClasses = [];
  const transformed = j(source)
    .find(j.ClassDeclaration, node => node.superClass?.type === 'Identifier' && node.superClass.name === 'Iterator')
    .forEach(path => {
      const node = path.node;
      const typeParameters = node.superTypeParameters?.params;
      if (typeParameters?.length !== 3) {
        throw new Error(`Expected Iterator<Yield, Return, Next> for ${node.id.name}`);
      }
      iteratorClasses.push(node.id.name);

      node.superClass = null;
      node.superTypeParameters = null;

      const hasSymbolIterator = node.body.body.some(
        member =>
          member.computed &&
          member.key.type === 'MemberExpression' &&
          member.key.object.name === 'Symbol' &&
          member.key.property.name === 'iterator'
      );
      if (!hasSymbolIterator) {
        const method = j.tsDeclareMethod(
          j.memberExpression(j.identifier('Symbol'), j.identifier('iterator')),
          [],
          j.tsTypeAnnotation(j.tsTypeReference(j.identifier(node.id.name)))
        );
        method.computed = true;
        node.body.body.push(method);
      }

      path.parent.insertAfter(
        j.exportNamedDeclaration(
          j.tsInterfaceDeclaration.from({
            id: j.identifier(node.id.name),
            body: j.tsInterfaceBody([]),
            extends: [
              j.tsExpressionWithTypeArguments(
                j.identifier('IteratorObject'),
                j.tsTypeParameterInstantiation(typeParameters)
              ),
            ],
          })
        )
      );
    })
    .toSource(options);

  return iteratorClasses.reduce((result, name) => {
    const classStart = result.indexOf(`export declare class ${name} {`);
    const commentEnd = result.lastIndexOf('*/', classStart);
    const commentStart = result.lastIndexOf('/**', commentEnd);
    const comment = result.slice(commentStart, commentEnd + 2);
    const start = comment.indexOf("This type extends JavaScript's `Iterator`");
    const seeLink = comment.indexOf('\n * @see', start);
    if (
      commentStart === -1 ||
      result.slice(commentEnd + 2, classStart).trim() !== '' ||
      start === -1 ||
      seeLink === -1
    ) {
      throw new Error(`Expected iterator helper comment for ${name}`);
    }
    const updated =
      comment.slice(0, start) +
      'Iterator helper methods are available when supported by the runtime.\n *' +
      comment.slice(seeLink);
    return result.slice(0, commentStart) + updated + result.slice(commentEnd + 2);
  }, transformed);
}

/**
 * Transform string enums to literal type
 * @param {string} source
 * @param {import('jscodeshift').API.j} j
 * @param {string[]} ignore
 * @returns {string}
 */
function transformStringEnums(source, j, ignore) {
  return j(source)
    .find(j.TSEnumDeclaration, node => {
      const ignored = ignore.includes(node.id.name);
      const isStringEnum = node.members.some(member => typeof member.initializer.value === 'string');
      return !ignored && isStringEnum;
    })
    .replaceWith(path => {
      const node = j.tsTypeAliasDeclaration.from({
        comments: path.node.comments ?? null,
        id: j.identifier(path.node.id.name),
        typeAnnotation: j.tsUnionType(
          path.node.members.map(member => {
            const type = j.tsLiteralType.from({
              comments: member.comments ?? null,
              literal: j.stringLiteral(member.initializer.value),
            });
            return type;
          })
        ),
      });
      return node;
    })
    .toSource(options);
}

/**
 * Transform `Credential` as union type
 * @param {string} source
 * @param {import('jscodeshift').API.j} j
 * @returns {string}
 */
function transformCredentialUnion(source, j) {
  let modified = source;
  modified = j(source)
    .find(
      j.ExportNamedDeclaration,
      node => node.declaration.type === 'TSEnumDeclaration' && node.declaration.id.name === 'CredentialType'
    )
    .remove()
    .toSource(options);

  modified = j(modified)
    .find(j.ExportNamedDeclaration, node => {
      return (
        node.declaration.id.name === 'Credential' &&
        (node.declaration.type === 'TSInterfaceDeclaration' || node.declaration.type === 'TSTypeAliasDeclaration')
      );
    })
    .replaceWith(path => {
      if (path.node.declaration.type === 'TSTypeAliasDeclaration') {
        return path.node;
      }
      const fieldComments = new Map(path.node.declaration.body.body.map(field => [field.key.name, field.comments]));
      const node = j.exportNamedDeclaration.from({
        comments: path.node.comments ?? null,
        declaration: j.tsTypeAliasDeclaration.from({
          id: j.identifier('Credential'),
          typeAnnotation: j.tsUnionType([
            // Default
            j.tsTypeLiteral.from({
              members: [
                j.tsPropertySignature(
                  j.identifier('type'),
                  j.tsTypeAnnotation(j.tsLiteralType(j.stringLiteral('Default')))
                ),
              ],
            }),
            // SSHKeyFromAgent
            j.tsTypeLiteral.from({
              members: [
                j.tsPropertySignature(
                  j.identifier('type'),
                  j.tsTypeAnnotation(j.tsLiteralType(j.stringLiteral('SSHKeyFromAgent')))
                ),
                j.tsPropertySignature(j.identifier('username'), j.tsTypeAnnotation(j.tsStringKeyword()), true),
              ],
            }),
            // SSHKeyFromPath
            j.tsTypeLiteral.from({
              members: [
                j.tsPropertySignature(
                  j.identifier('type'),
                  j.tsTypeAnnotation(j.tsLiteralType(j.stringLiteral('SSHKeyFromPath')))
                ),
                j.tsPropertySignature(j.identifier('username'), j.tsTypeAnnotation(j.tsStringKeyword()), true),
                j.tsPropertySignature(j.identifier('publicKeyPath'), j.tsTypeAnnotation(j.tsStringKeyword()), true),
                j.tsPropertySignature(j.identifier('privateKeyPath'), j.tsTypeAnnotation(j.tsStringKeyword())),
                j.tsPropertySignature(j.identifier('passphrase'), j.tsTypeAnnotation(j.tsStringKeyword()), true),
              ],
            }),
            // SSHKey
            j.tsTypeLiteral.from({
              members: [
                j.tsPropertySignature(
                  j.identifier('type'),
                  j.tsTypeAnnotation(j.tsLiteralType(j.stringLiteral('SSHKey')))
                ),
                j.tsPropertySignature(j.identifier('username'), j.tsTypeAnnotation(j.tsStringKeyword()), true),
                j.tsPropertySignature(j.identifier('publicKey'), j.tsTypeAnnotation(j.tsStringKeyword()), true),
                j.tsPropertySignature(j.identifier('privateKey'), j.tsTypeAnnotation(j.tsStringKeyword())),
                j.tsPropertySignature(j.identifier('passphrase'), j.tsTypeAnnotation(j.tsStringKeyword()), true),
              ],
            }),
            // Plain
            j.tsTypeLiteral.from({
              members: [
                j.tsPropertySignature(
                  j.identifier('type'),
                  j.tsTypeAnnotation(j.tsLiteralType(j.stringLiteral('Plain')))
                ),
                j.tsPropertySignature(j.identifier('username'), j.tsTypeAnnotation(j.tsStringKeyword()), true),
                j.tsPropertySignature(j.identifier('password'), j.tsTypeAnnotation(j.tsStringKeyword())),
              ],
            }),
            // CredentialHelper
            j.tsTypeLiteral.from({
              members: [
                j.tsPropertySignature(
                  j.identifier('type'),
                  j.tsTypeAnnotation(j.tsLiteralType(j.stringLiteral('CredentialHelper')))
                ),
                j.tsPropertySignature(j.identifier('username'), j.tsTypeAnnotation(j.tsStringKeyword()), true),
              ],
            }),
            // Username
            j.tsTypeLiteral.from({
              members: [
                j.tsPropertySignature(
                  j.identifier('type'),
                  j.tsTypeAnnotation(j.tsLiteralType(j.stringLiteral('Username')))
                ),
                j.tsPropertySignature(j.identifier('username'), j.tsTypeAnnotation(j.tsStringKeyword())),
              ],
            }),
          ]),
        }),
      });
      for (const variant of node.declaration.typeAnnotation.types) {
        for (const field of variant.members) {
          field.comments = fieldComments.get(field.key.name) ?? null;
        }
      }
      return node;
    })
    .toSource(options);

  return modified;
}

export const parser = 'ts';
