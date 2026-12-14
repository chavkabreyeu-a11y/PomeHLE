use crate::objc::{id, msg_class, objc_classes, ClassExports};

pub const CLASSES: ClassExports = objc_classes! {

@implementation UICollectionViewLayoutAttributes: NSObject
+ (id)layoutAttributesForCellWithIndexPath:(id)index_path {
    msg_class![env; Self new]
}
@end

@implementation UICollectionViewLayout: NSObject
@end

@implementation UICollectionViewFlowLayout: UICollectionViewLayout
@end

@implementation UICollectionView: UIScrollView
@end

@implementation UICollectionViewCell: UIView
@end

};
