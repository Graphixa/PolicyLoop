// Rich renderer-neutral projection; separate from the strict editor adapter.
export type Inline =
  | {type:'text'|'code';text:string}
  | {type:'emphasis'|'strong'|'strike';children:Inline[]}
  | {type:'link';destination:string;title:string;children:Inline[]}
  | {type:'hard_break'|'soft_break'};
export type RichDocument = {title:string;blocks:{level:number|null;children:Inline[]}[]};
type Mark = {type:string;attrs?:Record<string,unknown>};
type Node = {type?:string;text?:string;attrs?:Record<string,unknown>;marks?:Mark[];content?:Node[]};
export function toRichSemantic(title:string,root:Node):RichDocument {
  if(root.type!=='doc')throw new Error('Expected document root');
  return {title,blocks:(root.content??[]).map(block=>{
    const level=block.type==='paragraph'?null:block.attrs?.level;
    if(block.type!=='paragraph'&&(block.type!=='heading'||typeof level!=='number'||!Number.isInteger(level)||level<1||level>6))throw new Error('Unsupported block');
    const children:Inline[]=[];
    for(const node of block.content??[]){
      if(node.type==='hardBreak'&&!node.marks?.length){children.push({type:'hard_break'});continue;}
      if(node.type!=='text'||typeof node.text!=='string')throw new Error('Unsupported inline node');
      const marks=node.marks??[];
      if(marks.length>64)throw new Error('Inline nesting limit exceeded');
      let inline:Inline={type:'text',text:node.text};
      for(const mark of [...marks].reverse()){
        switch(mark.type){
          case 'bold':inline={type:'strong',children:[inline]};break;
          case 'italic':inline={type:'emphasis',children:[inline]};break;
          case 'strike':inline={type:'strike',children:[inline]};break;
          case 'code':
            if(inline.type!=='text')throw new Error('Unsupported marked code');
            inline={type:'code',text:inline.text};break;
          case 'link':
            if(typeof mark.attrs?.href!=='string'||(mark.attrs.title!=null&&typeof mark.attrs.title!=='string'))throw new Error('Invalid link attributes');
            inline={type:'link',destination:mark.attrs.href,title:typeof mark.attrs.title==='string'?mark.attrs.title:'',children:[inline]};break;
          default:throw new Error('Unsupported mark: '+mark.type);
        }
      }
      children.push(inline);
    }
    return {level:level as number|null,children};
  })};
}
